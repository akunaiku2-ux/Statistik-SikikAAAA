//! Strict, bounded importer for the structural subset of SmartPLS `.splsm` XML.
//!
//! The importer intentionally does not evaluate XML declarations beyond the
//! encoding, resolve entities, or mutate a Session. Only manifest/latent nodes
//! and directed connections are mapped into the request-model v1 structure.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Read;

use super::{
    allocation_error, file_io_error, object, parse_sem_model_spec, BridgeError, JsonValue,
    SemConstruct, SemLayoutPosition, SemModelSpecification, SemModeration, SemPath,
    MAX_MODEL_CONSTRUCTS, MAX_MODEL_IMPORT_FILE_BYTES, MAX_MODEL_INDICATORS,
    MAX_MODEL_LAYOUT_ENTRIES, MAX_MODEL_PATHS, MAX_MODEL_TEXT_BYTES,
};

const MAX_SPLSM_NODES: usize = MAX_MODEL_CONSTRUCTS + MAX_MODEL_INDICATORS;
const MAX_SPLSM_CONNECTIONS: usize = MAX_MODEL_INDICATORS + MAX_MODEL_PATHS;
const MAX_XML_DECLARATION_BYTES: usize = 512;
const MAX_XML_ATTRIBUTES_PER_ELEMENT: usize = 16;
const MAX_RAW_XML_ATTRIBUTE_BYTES: usize = MAX_MODEL_TEXT_BYTES * 16;

#[derive(Debug, Clone)]
enum SplsmNodeKind {
    Manifest { indicator: String },
    Latent { name: String },
}

#[derive(Debug, Clone)]
struct SplsmNode {
    id: String,
    kind: SplsmNodeKind,
    position: Option<SemLayoutPosition>,
}

#[derive(Debug, Clone)]
struct SplsmConnection {
    source: String,
    target: String,
}

#[derive(Debug, Default)]
struct SplsmDocument {
    nodes: Vec<SplsmNode>,
    connections: Vec<SplsmConnection>,
}

/// Reads and imports a bounded `.splsm` file without changing session state.
pub(super) fn import_file(path: &str) -> Result<JsonValue, BridgeError> {
    let bytes = read_file_bounded(path)?;
    let model = parse_model_xml(&bytes)?;
    let model_value = model_to_value(&model)?;
    let mut seen_indicators = HashSet::new();
    let indicators = model
        .constructs
        .iter()
        .flat_map(|construct| construct.indicators.iter())
        .filter(|indicator| seen_indicators.insert(indicator.as_str()))
        .map(|indicator| JsonValue::string(indicator.clone()));
    let warning = object(vec![
        ("code", JsonValue::string("W_MODEL_IMPORT_PARTIAL")),
        (
            "message_id",
            JsonValue::string("Model hanya diimpor sebagian."),
        ),
        (
            "message_en",
            JsonValue::string("The model was only partially imported."),
        ),
        (
            "omitted_features",
            JsonValue::array_from([
                JsonValue::string("dataset_binding"),
                JsonValue::string("estimator_settings"),
                JsonValue::string("manifest_layout"),
            ]),
        ),
    ]);
    Ok(object(vec![
        ("contract", JsonValue::string("1.0")),
        ("format", JsonValue::string("splsm")),
        ("importer_version", JsonValue::string("1.0")),
        ("format_version", JsonValue::Null),
        ("status", JsonValue::string("partial")),
        (
            "dataset_binding",
            object(vec![
                ("status", JsonValue::string("unbound")),
                ("dataset_id", JsonValue::Null),
                ("indicator_names", JsonValue::array_from(indicators)),
            ]),
        ),
        ("model", model_value),
        ("warnings", JsonValue::array_from([warning])),
    ]))
}

fn read_file_bounded(path: &str) -> Result<Vec<u8>, BridgeError> {
    let path_metadata =
        std::fs::metadata(path).map_err(|error| file_io_error(path, "inspect", &error))?;
    if !path_metadata.is_file() {
        return Err(unsupported_splsm_error("path must refer to a regular file"));
    }
    if path_metadata.len() > MAX_MODEL_IMPORT_FILE_BYTES {
        return Err(unsupported_splsm_error(
            "file exceeds the 16 MiB import limit",
        ));
    }
    let file = std::fs::File::open(path).map_err(|error| file_io_error(path, "read", &error))?;
    let metadata = file
        .metadata()
        .map_err(|error| file_io_error(path, "inspect", &error))?;
    if !metadata.is_file() {
        return Err(unsupported_splsm_error("path must refer to a regular file"));
    }
    let file_len = metadata.len();
    if file_len > MAX_MODEL_IMPORT_FILE_BYTES {
        return Err(unsupported_splsm_error(
            "file exceeds the 16 MiB import limit",
        ));
    }
    let initial_capacity = usize::try_from(file_len).map_err(|_| allocation_error())?;
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(initial_capacity)
        .map_err(|_| allocation_error())?;
    let mut limited = file.take(MAX_MODEL_IMPORT_FILE_BYTES + 1);
    limited
        .read_to_end(&mut bytes)
        .map_err(|error| file_io_error(path, "read", &error))?;
    if bytes.len() as u64 > MAX_MODEL_IMPORT_FILE_BYTES {
        return Err(unsupported_splsm_error(
            "file exceeds the 16 MiB import limit",
        ));
    }
    Ok(bytes)
}

fn unsupported_splsm_error(technical: &str) -> BridgeError {
    BridgeError::new(
        "E_FILE_FORMAT_UNSUPPORTED",
        "Struktur file SmartPLS tidak valid atau belum didukung.",
        "The SmartPLS model file is malformed or not supported.",
        technical,
    )
}

fn parse_model_xml(bytes: &[u8]) -> Result<SemModelSpecification, BridgeError> {
    if bytes.len() as u64 > MAX_MODEL_IMPORT_FILE_BYTES {
        return Err(unsupported_splsm_error(
            "file exceeds the 16 MiB import limit",
        ));
    }
    let xml = decode_xml(bytes)?;
    let document = SplsmXmlParser::new(&xml).parse()?;
    let latent_nodes = document
        .nodes
        .iter()
        .filter(|node| matches!(&node.kind, SplsmNodeKind::Latent { .. }))
        .collect::<Vec<_>>();
    if latent_nodes.is_empty() || latent_nodes.len() > MAX_MODEL_CONSTRUCTS {
        return Err(unsupported_splsm_error(
            "the document must contain between 1 and 256 latent nodes",
        ));
    }

    let mut nodes_by_id = HashMap::with_capacity(document.nodes.len());
    for node in &document.nodes {
        nodes_by_id.insert(node.id.as_str(), node);
    }
    let mut construct_ids = HashMap::with_capacity(latent_nodes.len());
    for node in &latent_nodes {
        let construct_id = format!("latent-{}", node.id);
        if construct_id.len() > MAX_MODEL_TEXT_BYTES {
            return Err(unsupported_splsm_error(
                "a latent node ID exceeds the request-model text limit",
            ));
        }
        construct_ids.insert(node.id.as_str(), construct_id);
    }

    let mut indicators_by_latent =
        HashMap::<String, Vec<String>>::with_capacity(latent_nodes.len());
    let mut modes_by_latent = HashMap::<String, &'static str>::with_capacity(latent_nodes.len());
    for node in &latent_nodes {
        indicators_by_latent.insert(node.id.clone(), Vec::new());
    }
    let mut paths = Vec::new();
    let mut path_keys: HashSet<(String, String)> =
        HashSet::with_capacity(document.connections.len());
    let mut connected_manifest_ids = HashSet::new();
    for connection in &document.connections {
        let source = nodes_by_id.get(connection.source.as_str()).ok_or_else(|| {
            unsupported_splsm_error("connection source references an unknown node")
        })?;
        let target = nodes_by_id.get(connection.target.as_str()).ok_or_else(|| {
            unsupported_splsm_error("connection target references an unknown node")
        })?;
        match (&source.kind, &target.kind) {
            (SplsmNodeKind::Latent { .. }, SplsmNodeKind::Manifest { indicator }) => {
                connected_manifest_ids.insert(target.id.as_str());
                add_indicator(
                    &mut indicators_by_latent,
                    &mut modes_by_latent,
                    &source.id,
                    indicator,
                    "reflective",
                )?;
            }
            (SplsmNodeKind::Manifest { indicator }, SplsmNodeKind::Latent { .. }) => {
                connected_manifest_ids.insert(source.id.as_str());
                add_indicator(
                    &mut indicators_by_latent,
                    &mut modes_by_latent,
                    &target.id,
                    indicator,
                    "formative",
                )?;
            }
            (SplsmNodeKind::Latent { .. }, SplsmNodeKind::Latent { .. }) => {
                let from = construct_ids
                    .get(source.id.as_str())
                    .ok_or_else(|| unsupported_splsm_error("latent source has no construct ID"))?;
                let to = construct_ids
                    .get(target.id.as_str())
                    .ok_or_else(|| unsupported_splsm_error("latent target has no construct ID"))?;
                if from == to || !path_keys.insert((from.clone(), to.clone())) {
                    return Err(unsupported_splsm_error(
                        "self or duplicate structural paths are not supported",
                    ));
                }
                paths.push(SemPath {
                    from: from.clone(),
                    to: to.clone(),
                });
            }
            (SplsmNodeKind::Manifest { .. }, SplsmNodeKind::Manifest { .. }) => {
                return Err(unsupported_splsm_error(
                    "manifest-to-manifest connections are not supported",
                ));
            }
        }
    }
    if document.nodes.iter().any(|node| {
        matches!(&node.kind, SplsmNodeKind::Manifest { .. })
            && !connected_manifest_ids.contains(node.id.as_str())
    }) {
        return Err(unsupported_splsm_error(
            "unconnected manifest nodes are not supported",
        ));
    }
    if paths.len() > MAX_MODEL_PATHS {
        return Err(unsupported_splsm_error("too many structural paths"));
    }

    let mut constructs = Vec::with_capacity(latent_nodes.len());
    let mut layout = BTreeMap::new();
    for node in latent_nodes {
        let name = match &node.kind {
            SplsmNodeKind::Latent { name } => name.clone(),
            SplsmNodeKind::Manifest { .. } => continue,
        };
        let indicators = indicators_by_latent.remove(&node.id).unwrap_or_default();
        if indicators.is_empty() {
            return Err(unsupported_splsm_error(
                "each imported latent construct must have at least one direct indicator",
            ));
        }
        let mode = modes_by_latent
            .get(&node.id)
            .copied()
            .ok_or_else(|| unsupported_splsm_error("indicator direction is ambiguous"))?;
        let id = construct_ids
            .get(node.id.as_str())
            .cloned()
            .ok_or_else(|| unsupported_splsm_error("latent node has no construct ID"))?;
        constructs.push(SemConstruct {
            id: id.clone(),
            name,
            mode: mode.to_owned(),
            indicators,
            higher_order: None,
        });
        if let Some(position) = node.position {
            layout.insert(id, position);
        }
    }
    if layout.len() > MAX_MODEL_LAYOUT_ENTRIES {
        return Err(unsupported_splsm_error("too many latent layout entries"));
    }

    let model = SemModelSpecification {
        constructs,
        paths,
        moderations: Vec::<SemModeration>::new(),
        layout,
    };
    let model_json = model_to_value(&model)?;
    parse_sem_model_spec(&model_json)
        .map_err(|_| unsupported_splsm_error("imported graph violates request-model v1.0 limits"))
}

fn add_indicator(
    indicators_by_latent: &mut HashMap<String, Vec<String>>,
    modes_by_latent: &mut HashMap<String, &'static str>,
    latent_id: &str,
    indicator: &str,
    mode: &'static str,
) -> Result<(), BridgeError> {
    let indicators = indicators_by_latent.get_mut(latent_id).ok_or_else(|| {
        unsupported_splsm_error("indicator edge does not reference a latent node")
    })?;
    if indicators.iter().any(|actual| actual == indicator) {
        return Err(unsupported_splsm_error(
            "a construct has a duplicate indicator binding",
        ));
    }
    if modes_by_latent
        .get(latent_id)
        .is_some_and(|actual| *actual != mode)
    {
        return Err(unsupported_splsm_error(
            "mixed reflective/formative indicator directions are not supported",
        ));
    }
    indicators.push(indicator.to_owned());
    modes_by_latent.insert(latent_id.to_owned(), mode);
    Ok(())
}

fn model_to_value(model: &SemModelSpecification) -> Result<JsonValue, BridgeError> {
    let mut constructs = Vec::with_capacity(model.constructs.len());
    for construct in &model.constructs {
        let mut fields = vec![
            ("id", JsonValue::string(construct.id.clone())),
            ("name", JsonValue::string(construct.name.clone())),
            ("mode", JsonValue::string(construct.mode.clone())),
            (
                "indicators",
                JsonValue::array_from(
                    construct
                        .indicators
                        .iter()
                        .map(|indicator| JsonValue::string(indicator.clone())),
                ),
            ),
        ];
        if let Some(higher_order) = &construct.higher_order {
            fields.push((
                "higher_order",
                object(vec![
                    (
                        "lower",
                        JsonValue::array_from(
                            higher_order
                                .lower
                                .iter()
                                .map(|id| JsonValue::string(id.clone())),
                        ),
                    ),
                    ("approach", JsonValue::string(higher_order.approach.clone())),
                ]),
            ));
        }
        constructs.push(object(fields));
    }
    let paths = model
        .paths
        .iter()
        .map(|path| {
            object(vec![
                ("from", JsonValue::string(path.from.clone())),
                ("to", JsonValue::string(path.to.clone())),
            ])
        })
        .collect::<Vec<_>>();
    let moderations = model
        .moderations
        .iter()
        .map(|moderation| {
            object(vec![
                ("moderator", JsonValue::string(moderation.moderator.clone())),
                ("path_from", JsonValue::string(moderation.path_from.clone())),
                ("path_to", JsonValue::string(moderation.path_to.clone())),
                ("approach", JsonValue::string(moderation.approach.clone())),
            ])
        })
        .collect::<Vec<_>>();
    let mut layout = JsonValue::object();
    for (id, position) in &model.layout {
        let x = JsonValue::number_f64(position.x)
            .map_err(|_| unsupported_splsm_error("layout x must be finite"))?;
        let y = JsonValue::number_f64(position.y)
            .map_err(|_| unsupported_splsm_error("layout y must be finite"))?;
        let _ = layout.insert(id.clone(), object(vec![("x", x), ("y", y)]));
    }
    Ok(object(vec![
        ("constructs", JsonValue::Array(constructs)),
        ("paths", JsonValue::Array(paths)),
        ("moderations", JsonValue::Array(moderations)),
        ("layout", layout),
    ]))
}

fn decode_xml(bytes: &[u8]) -> Result<String, BridgeError> {
    if bytes.len() as u64 > MAX_MODEL_IMPORT_FILE_BYTES {
        return Err(unsupported_splsm_error(
            "file exceeds the 16 MiB import limit",
        ));
    }
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    let encoding = declared_encoding(bytes)?
        .unwrap_or_else(|| "utf-8".to_owned())
        .to_ascii_lowercase();
    match encoding.as_str() {
        "utf-8" | "utf8" => String::from_utf8(bytes.to_vec())
            .map_err(|_| unsupported_splsm_error("XML is not valid UTF-8")),
        "iso-8859-1" | "iso8859-1" | "latin1" | "latin-1" => {
            Ok(bytes.iter().map(|byte| char::from(*byte)).collect())
        }
        other => Err(unsupported_splsm_error(&format!(
            "XML character encoding is not supported: {other}"
        ))),
    }
}

fn declared_encoding(bytes: &[u8]) -> Result<Option<String>, BridgeError> {
    if !bytes.starts_with(b"<?xml") {
        return Ok(None);
    }
    let declaration_end = bytes
        .windows(2)
        .position(|window| window == b"?>")
        .map(|position| position + 2)
        .ok_or_else(|| unsupported_splsm_error("XML declaration is not terminated"))?;
    if declaration_end > MAX_XML_DECLARATION_BYTES {
        return Err(unsupported_splsm_error("XML declaration is too long"));
    }
    let declaration = std::str::from_utf8(&bytes[..declaration_end])
        .map_err(|_| unsupported_splsm_error("XML declaration must be ASCII-compatible"))?;
    if declaration_attribute(declaration, "version")?.as_deref() != Some("1.0") {
        return Err(unsupported_splsm_error(
            "only XML 1.0 declarations are supported",
        ));
    }
    declaration_attribute(declaration, "encoding")
}

fn declaration_attribute(declaration: &str, key: &str) -> Result<Option<String>, BridgeError> {
    let lower = declaration.to_ascii_lowercase();
    let Some(index) = lower.find(key) else {
        return Ok(None);
    };
    let rest = declaration[index + key.len()..].trim_start();
    let Some(rest) = rest.strip_prefix('=') else {
        return Err(unsupported_splsm_error(
            "XML declaration attribute is malformed",
        ));
    };
    let rest = rest.trim_start();
    let Some(quote) = rest
        .chars()
        .next()
        .filter(|quote| matches!(*quote, '\'' | '"'))
    else {
        return Err(unsupported_splsm_error(
            "XML declaration values must be quoted",
        ));
    };
    let value = &rest[quote.len_utf8()..];
    let end = value
        .find(quote)
        .ok_or_else(|| unsupported_splsm_error("XML declaration value is not terminated"))?;
    Ok(Some(value[..end].to_owned()))
}

struct SplsmXmlParser<'a> {
    xml: &'a str,
    position: usize,
    open_tags: Vec<String>,
    document: SplsmDocument,
    node_ids: HashSet<String>,
    root_seen: bool,
    root_closed: bool,
    manifest_count: usize,
    latent_count: usize,
}

impl<'a> SplsmXmlParser<'a> {
    fn new(xml: &'a str) -> Self {
        Self {
            xml,
            position: 0,
            open_tags: Vec::new(),
            document: SplsmDocument::default(),
            node_ids: HashSet::new(),
            root_seen: false,
            root_closed: false,
            manifest_count: 0,
            latent_count: 0,
        }
    }

    fn parse(mut self) -> Result<SplsmDocument, BridgeError> {
        while self.position < self.xml.len() {
            if !self.xml[self.position..].starts_with('<') {
                self.skip_text()?;
            } else if self.xml[self.position..].starts_with("<!--") {
                self.skip_comment()?;
            } else if self.xml[self.position..].starts_with("<?") {
                self.skip_processing_instruction()?;
            } else if self.xml[self.position..].starts_with("</") {
                self.parse_end_tag()?;
            } else if self.xml[self.position..].starts_with("<!") {
                return Err(unsupported_splsm_error(
                    "DTD, entity declarations, and CDATA are not supported",
                ));
            } else {
                self.parse_start_tag()?;
            }
        }
        if !self.root_seen || !self.root_closed || !self.open_tags.is_empty() {
            return Err(unsupported_splsm_error("XML document is incomplete"));
        }
        Ok(self.document)
    }

    fn skip_text(&mut self) -> Result<(), BridgeError> {
        let rest = &self.xml[self.position..];
        let end = rest.find('<').unwrap_or(rest.len());
        if !rest[..end].chars().all(char::is_whitespace) {
            return Err(unsupported_splsm_error(
                "text content is not supported in model elements",
            ));
        }
        self.position += end;
        Ok(())
    }

    fn skip_comment(&mut self) -> Result<(), BridgeError> {
        let content_start = self.position + "<!--".len();
        let rest = &self.xml[content_start..];
        let end = rest
            .find("-->")
            .ok_or_else(|| unsupported_splsm_error("XML comment is not terminated"))?;
        if rest[..end].contains("--") {
            return Err(unsupported_splsm_error(
                "XML comment contains an invalid '--'",
            ));
        }
        self.position = content_start + end + "-->".len();
        Ok(())
    }

    fn skip_processing_instruction(&mut self) -> Result<(), BridgeError> {
        let content_start = self.position + "<?".len();
        let rest = &self.xml[content_start..];
        let end = rest.find("?>").ok_or_else(|| {
            unsupported_splsm_error("XML processing instruction is not terminated")
        })?;
        self.position = content_start + end + "?>".len();
        Ok(())
    }

    fn parse_start_tag(&mut self) -> Result<(), BridgeError> {
        self.position += 1;
        let (name, attributes, self_closing) = self.read_start_tag()?;
        if self.root_closed {
            return Err(unsupported_splsm_error("content follows the root element"));
        }
        if !self.root_seen {
            if name != "model" || !attributes.is_empty() {
                return Err(unsupported_splsm_error(
                    "the root element must be an attribute-free <model>",
                ));
            }
            self.root_seen = true;
            if self_closing {
                self.root_closed = true;
            } else {
                self.open_tags.push(name);
            }
            return Ok(());
        }
        if self.open_tags.len() != 1 || self.open_tags[0] != "model" {
            return Err(unsupported_splsm_error(
                "model elements must be direct children of <model>",
            ));
        }
        match name.as_str() {
            "manifest" => self.add_manifest(&attributes)?,
            "latent" => self.add_latent(&attributes)?,
            "connection" => self.add_connection(&attributes)?,
            _ => {
                return Err(unsupported_splsm_error(&format!(
                    "unsupported model element <{name}>"
                )));
            }
        }
        if !self_closing {
            self.open_tags.push(name);
        }
        Ok(())
    }

    fn parse_end_tag(&mut self) -> Result<(), BridgeError> {
        self.position += 2;
        self.skip_ascii_whitespace();
        let name = self.read_name()?;
        self.skip_ascii_whitespace();
        if self.peek_byte() != Some(b'>') {
            return Err(unsupported_splsm_error("malformed XML end tag"));
        }
        self.position += 1;
        let open = self
            .open_tags
            .pop()
            .ok_or_else(|| unsupported_splsm_error("unexpected XML end tag"))?;
        if open != name {
            return Err(unsupported_splsm_error(
                "XML elements are not properly nested",
            ));
        }
        if name == "model" {
            self.root_closed = true;
        }
        Ok(())
    }

    fn read_start_tag(&mut self) -> Result<(String, BTreeMap<String, String>, bool), BridgeError> {
        self.skip_ascii_whitespace();
        let name = self.read_name()?;
        let mut attributes = BTreeMap::new();
        loop {
            self.skip_ascii_whitespace();
            match self.peek_byte() {
                Some(b'>') => {
                    self.position += 1;
                    return Ok((name, attributes, false));
                }
                Some(b'/') if self.xml[self.position..].starts_with("/>") => {
                    self.position += 2;
                    return Ok((name, attributes, true));
                }
                Some(_) => {
                    if attributes.len() >= MAX_XML_ATTRIBUTES_PER_ELEMENT {
                        return Err(unsupported_splsm_error(
                            "XML elements may contain at most 16 attributes",
                        ));
                    }
                    let key = self.read_name()?;
                    self.skip_ascii_whitespace();
                    if self.peek_byte() != Some(b'=') {
                        return Err(unsupported_splsm_error(
                            "XML attributes must have a quoted value",
                        ));
                    }
                    self.position += 1;
                    self.skip_ascii_whitespace();
                    let quote = self
                        .peek_byte()
                        .filter(|byte| matches!(*byte, b'\'' | b'"'))
                        .ok_or_else(|| unsupported_splsm_error("XML attributes must use quotes"))?;
                    self.position += 1;
                    let value_start = self.position;
                    while let Some(byte) = self.peek_byte() {
                        if byte == quote {
                            break;
                        }
                        if byte == b'<' {
                            return Err(unsupported_splsm_error(
                                "'<' is not allowed in XML attribute values",
                            ));
                        }
                        self.position += 1;
                    }
                    if self.peek_byte() != Some(quote) {
                        return Err(unsupported_splsm_error(
                            "XML attribute value is not terminated",
                        ));
                    }
                    let raw_value = &self.xml[value_start..self.position];
                    self.position += 1;
                    let value = decode_attribute(raw_value)?;
                    if attributes.insert(key, value).is_some() {
                        return Err(unsupported_splsm_error("duplicate XML attribute"));
                    }
                }
                None => return Err(unsupported_splsm_error("XML start tag is not terminated")),
            }
        }
    }

    fn read_name(&mut self) -> Result<String, BridgeError> {
        let start = self.position;
        while let Some(byte) = self.peek_byte() {
            if is_xml_name_byte(byte) {
                self.position += 1;
                if self.position - start > MAX_MODEL_TEXT_BYTES {
                    return Err(unsupported_splsm_error(
                        "XML element or attribute name exceeds the 256-byte limit",
                    ));
                }
            } else {
                break;
            }
        }
        if self.position == start {
            return Err(unsupported_splsm_error(
                "XML element or attribute name is invalid",
            ));
        }
        Ok(self.xml[start..self.position].to_owned())
    }

    fn add_manifest(&mut self, attributes: &BTreeMap<String, String>) -> Result<(), BridgeError> {
        reject_unknown_attributes(
            attributes,
            &[
                "datacolumn",
                "visible",
                "name",
                "x",
                "y",
                "id",
                "width",
                "height",
            ],
            "manifest",
        )?;
        self.manifest_count += 1;
        if self.manifest_count > MAX_MODEL_INDICATORS {
            return Err(unsupported_splsm_error("too many manifest nodes"));
        }
        validate_optional_boolean(attributes, "visible")?;
        validate_optional_dimension(attributes, "width")?;
        validate_optional_dimension(attributes, "height")?;
        let id = required_model_text(attributes, "id")?;
        let indicator = attributes
            .get("datacolumn")
            .or_else(|| attributes.get("name"))
            .ok_or_else(|| unsupported_splsm_error("manifest requires datacolumn or name"))?;
        validate_model_text(indicator)?;
        let position = parse_position(attributes)?;
        self.push_node(SplsmNode {
            id,
            kind: SplsmNodeKind::Manifest {
                indicator: indicator.clone(),
            },
            position,
        })
    }

    fn add_latent(&mut self, attributes: &BTreeMap<String, String>) -> Result<(), BridgeError> {
        reject_unknown_attributes(
            attributes,
            &[
                "visible",
                "name",
                "x",
                "y",
                "id",
                "width",
                "height",
                "folded",
                "alignment",
            ],
            "latent",
        )?;
        self.latent_count += 1;
        if self.latent_count > MAX_MODEL_CONSTRUCTS {
            return Err(unsupported_splsm_error("too many latent nodes"));
        }
        validate_optional_boolean(attributes, "visible")?;
        validate_optional_boolean(attributes, "folded")?;
        validate_optional_dimension(attributes, "width")?;
        validate_optional_dimension(attributes, "height")?;
        if attributes
            .get("alignment")
            .is_some_and(|alignment| alignment.trim().is_empty())
        {
            return Err(unsupported_splsm_error("latent alignment is empty"));
        }
        let id = required_model_text(attributes, "id")?;
        let name = required_model_text(attributes, "name")?;
        let position = parse_position(attributes)?;
        self.push_node(SplsmNode {
            id,
            kind: SplsmNodeKind::Latent { name },
            position,
        })
    }

    fn add_connection(&mut self, attributes: &BTreeMap<String, String>) -> Result<(), BridgeError> {
        reject_unknown_attributes(attributes, &["visible", "source", "target"], "connection")?;
        validate_optional_boolean(attributes, "visible")?;
        if self.document.connections.len() >= MAX_SPLSM_CONNECTIONS {
            return Err(unsupported_splsm_error("too many model connections"));
        }
        let source = required_model_text(attributes, "source")?;
        let target = required_model_text(attributes, "target")?;
        self.document
            .connections
            .push(SplsmConnection { source, target });
        Ok(())
    }

    fn push_node(&mut self, node: SplsmNode) -> Result<(), BridgeError> {
        if self.document.nodes.len() >= MAX_SPLSM_NODES {
            return Err(unsupported_splsm_error("too many model nodes"));
        }
        if !self.node_ids.insert(node.id.clone()) {
            return Err(unsupported_splsm_error("node IDs must be unique"));
        }
        self.document.nodes.push(node);
        Ok(())
    }

    fn skip_ascii_whitespace(&mut self) {
        while self
            .peek_byte()
            .is_some_and(|byte| byte.is_ascii_whitespace())
        {
            self.position += 1;
        }
    }

    fn peek_byte(&self) -> Option<u8> {
        self.xml.as_bytes().get(self.position).copied()
    }
}

fn is_xml_name_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.')
}

fn reject_unknown_attributes(
    attributes: &BTreeMap<String, String>,
    allowed: &[&str],
    element: &str,
) -> Result<(), BridgeError> {
    if let Some(key) = attributes
        .keys()
        .find(|key| !allowed.contains(&key.as_str()))
    {
        return Err(unsupported_splsm_error(&format!(
            "unsupported attribute {key:?} on <{element}>"
        )));
    }
    Ok(())
}

fn required_model_text(
    attributes: &BTreeMap<String, String>,
    key: &str,
) -> Result<String, BridgeError> {
    let value = attributes
        .get(key)
        .ok_or_else(|| unsupported_splsm_error(&format!("required attribute {key} is missing")))?;
    validate_model_text(value)?;
    Ok(value.clone())
}

fn validate_model_text(value: &str) -> Result<(), BridgeError> {
    if value.trim().is_empty()
        || value.len() > MAX_MODEL_TEXT_BYTES
        || value.chars().any(char::is_control)
    {
        return Err(unsupported_splsm_error(
            "model text must be nonempty, control-free, and at most 256 UTF-8 bytes",
        ));
    }
    Ok(())
}

fn validate_optional_boolean(
    attributes: &BTreeMap<String, String>,
    key: &str,
) -> Result<(), BridgeError> {
    if attributes
        .get(key)
        .is_some_and(|value| !matches!(value.as_str(), "true" | "false"))
    {
        return Err(unsupported_splsm_error(&format!(
            "attribute {key} must be 'true' or 'false'"
        )));
    }
    Ok(())
}

fn validate_optional_dimension(
    attributes: &BTreeMap<String, String>,
    key: &str,
) -> Result<(), BridgeError> {
    if let Some(value) = attributes.get(key) {
        if value
            .parse::<u64>()
            .ok()
            .filter(|dimension| *dimension > 0)
            .is_none()
        {
            return Err(unsupported_splsm_error(&format!(
                "attribute {key} must be a positive integer"
            )));
        }
    }
    Ok(())
}

fn parse_position(
    attributes: &BTreeMap<String, String>,
) -> Result<Option<SemLayoutPosition>, BridgeError> {
    let x = parse_coordinate(attributes, "x")?;
    let y = parse_coordinate(attributes, "y")?;
    match (x, y) {
        (Some(x), Some(y)) => Ok(Some(SemLayoutPosition { x, y })),
        (None, None) => Ok(None),
        _ => Err(unsupported_splsm_error(
            "layout coordinates require both x and y",
        )),
    }
}

fn parse_coordinate(
    attributes: &BTreeMap<String, String>,
    key: &str,
) -> Result<Option<f64>, BridgeError> {
    match attributes.get(key) {
        None => Ok(None),
        Some(value) => {
            let number = value
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|number| number.is_finite())
                .ok_or_else(|| {
                    unsupported_splsm_error(&format!("attribute {key} is not finite"))
                })?;
            Ok(Some(number))
        }
    }
}

fn decode_attribute(raw: &str) -> Result<String, BridgeError> {
    if raw.len() > MAX_RAW_XML_ATTRIBUTE_BYTES {
        return Err(unsupported_splsm_error(
            "encoded XML attribute exceeds the 4096-byte limit",
        ));
    }
    let mut output = String::with_capacity(raw.len());
    let mut chars = raw.char_indices().peekable();
    while let Some((index, character)) = chars.next() {
        if character != '&' {
            output.push(character);
        } else {
            let entity_start = index + character.len_utf8();
            let relative_end = raw[entity_start..]
                .find(';')
                .ok_or_else(|| unsupported_splsm_error("XML entity reference is not terminated"))?;
            let entity_end = entity_start + relative_end;
            let entity = &raw[entity_start..entity_end];
            while chars
                .peek()
                .is_some_and(|(offset, _)| *offset <= entity_end)
            {
                let _ = chars.next();
            }
            let decoded = match entity {
                "amp" => '&',
                "lt" => '<',
                "gt" => '>',
                "apos" => '\'',
                "quot" => '"',
                numeric if numeric.starts_with("#x") || numeric.starts_with("#X") => {
                    let codepoint = u32::from_str_radix(&numeric[2..], 16)
                        .map_err(|_| unsupported_splsm_error("invalid hexadecimal XML entity"))?;
                    char::from_u32(codepoint)
                        .ok_or_else(|| unsupported_splsm_error("invalid XML code point"))?
                }
                numeric if numeric.starts_with('#') => {
                    let codepoint = numeric[1..]
                        .parse::<u32>()
                        .map_err(|_| unsupported_splsm_error("invalid decimal XML entity"))?;
                    char::from_u32(codepoint)
                        .ok_or_else(|| unsupported_splsm_error("invalid XML code point"))?
                }
                _ => return Err(unsupported_splsm_error("unknown XML entities are disabled")),
            };
            output.push(decoded);
        }
        if output.len() > MAX_MODEL_TEXT_BYTES || output.chars().any(char::is_control) {
            return Err(unsupported_splsm_error(
                "XML attribute exceeds the text limit or contains a control character",
            ));
        }
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::parse_model_xml;

    #[test]
    fn latin1_splsm_names_are_converted_to_utf8() {
        let xml = b"<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?><model><manifest id=\"m1\" name=\"x\" datacolumn=\"x\"/><latent id=\"c1\" name=\"Caf\xe9\"/><connection source=\"c1\" target=\"m1\"/></model>";
        let model = parse_model_xml(xml).unwrap();
        assert_eq!(model.constructs[0].name, "Café");
    }

    #[test]
    fn splsm_xml_does_not_expand_external_or_unrecognized_entities() {
        for xml in [
            b"<!DOCTYPE model [<!ENTITY x SYSTEM 'file:///etc/passwd'>]><model/>".as_slice(),
            b"<model><manifest id=\"m1\" name=\"&external;\" datacolumn=\"x\"/><latent id=\"c1\" name=\"A\"/><connection source=\"c1\" target=\"m1\"/></model>".as_slice(),
        ] {
            let error = parse_model_xml(xml).unwrap_err();
            assert_eq!(
                super::super::parse_json(&error.error_json)
                    .unwrap()
                    .get("code")
                    .and_then(super::super::JsonValue::as_str),
                Some("E_FILE_FORMAT_UNSUPPORTED")
            );
        }
    }
}
