#!/usr/bin/env Rscript
# Independent base-R multivariable OLS references; never linked into Android.
args <- commandArgs(trailingOnly = TRUE)
if (length(args) != 1L) stop('Usage: Rscript generate_multivariate.R OUTPUT_DIRECTORY')
out <- args[[1L]]
dir.create(file.path(out, 'general.reg.ols'), recursive = TRUE, showWarnings = FALSE)
info <- capture.output(sessionInfo())
json_string <- function(x) {
  chars <- utf8ToInt(enc2utf8(x))
  encoded <- vapply(chars, function(n) {
    if (n == 34L) return('\\"')
    if (n == 92L) return('\\\\')
    if (n < 32L) return(sprintf('\\u%04x', n))
    intToUtf8(n)
  }, character(1))
  paste0('"', paste0(encoded, collapse = ''), '"')
}
json_encode <- function(x) {
  if (is.null(x)) return('null')
  if (is.list(x)) {
    if (!is.null(names(x)) && all(nzchar(names(x)))) {
      pairs <- vapply(seq_along(x), function(i) paste0(json_string(names(x)[i]), ':', json_encode(x[[i]])), character(1))
      return(paste0('{', paste0(pairs, collapse = ','), '}'))
    }
    return(paste0('[', paste0(vapply(x, json_encode, character(1)), collapse = ','), ']'))
  }
  if (length(x) != 1L || inherits(x, 'AsIs')) {
    return(paste0('[', paste0(vapply(seq_along(x), function(i) json_encode(x[[i]]), character(1)), collapse = ','), ']'))
  }
  if (is.character(x)) return(json_string(x))
  if (is.logical(x) && !is.na(x)) return(if (x) 'true' else 'false')
  if (is.numeric(x) && is.finite(x)) return(sprintf('%.17g', x))
  stop('Unsupported or non-finite JSON value')
}

for (i in seq_len(12L)) {
  x1 <- seq_len(20L) - 10.5
  x2 <- rep(c(-3, 1, 2, 0, 4), 4) + i / 20 * rep(c(-1, 1), 10)
  x3 <- rep(c(1, -2, 0, 3), 5) + i / 50 * c(seq_len(10), -seq_len(10))
  y <- 2 + (1 + i / 30) * x1 - 0.7 * x2 + 0.4 * x3 +
    rep(c(0.5, -0.5, 0.25, -0.25), 5)
  if (i %% 3L == 0L) { x2[2] <- NA_real_; y[7] <- NA_real_ }
  fit <- lm(y ~ x1 + x2 + x3, na.action = na.omit)
  stats <- summary(fit)
  coef <- coef(stats)
  values <- function(v) lapply(v, function(value) if (is.na(value)) NULL else value)
  expected <- list(intercept = unname(coef[1, 1]), x1 = unname(coef[2, 1]),
                   x2 = unname(coef[3, 1]), x3 = unname(coef[4, 1]),
                   intercept_se = unname(coef[1, 2]), x1_se = unname(coef[2, 2]),
                   x2_se = unname(coef[3, 2]), x3_se = unname(coef[4, 2]),
                   residual_df = unname(df.residual(fit)), r_squared = unname(stats$r.squared))
  request <- list(contract = '1.0', method_id = 'general.reg.ols', dataset_id = 'fixture',
                  profile = 'neutral', roles = list(dependent = I('y'), predictors = c('x1','x2','x3')),
                  options = list(include_intercept = TRUE), seed = 1729)
  fixture <- list(method_id = 'general.reg.ols', profile = 'neutral', request = request,
                  dataset = list(format = 'inline_columns', columns = list(x1 = values(x1), x2 = values(x2), x3 = values(x3), y = values(y))),
                  expected = expected, tolerance = list(abs = 1e-10, rel = 0),
                  r_session_info = info, seed = 1729)
  writeLines(json_encode(fixture), file.path(out, 'general.reg.ols', sprintf('multi_%02d.json', i)), useBytes = TRUE)
}
cat('Generated 12 multivariable OLS base-R fixtures in', out, '\n')
