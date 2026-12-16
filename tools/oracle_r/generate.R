#!/usr/bin/env Rscript
# Independent base-R references; generated files are development artifacts only.
args <- commandArgs(trailingOnly = TRUE)
if (length(args) != 1L) stop('Usage: Rscript generate.R OUTPUT_DIRECTORY')
out <- args[[1L]]
dir.create(out, recursive = TRUE, showWarnings = FALSE)
info <- capture.output(sessionInfo())
# Minimal JSON encoder for the primitive values in these fixtures. Rejects
# unsupported/non-finite values rather than silently writing invalid JSON.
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
seed <- 1729L

write_case <- function(id, case, data, roles, options, expected) {
  request <- list(contract = '1.0', method_id = id, dataset_id = 'fixture',
                  profile = 'neutral', roles = roles, options = options, seed = seed)
  fixture <- list(method_id = id, profile = 'neutral', request = request,
                  dataset = list(format = 'inline_columns', columns = data),
                  expected = expected, tolerance = list(abs = 1e-10, rel = 1e-10),
                  r_session_info = info, seed = seed)
  dir <- file.path(out, id)
  dir.create(dir, recursive = TRUE, showWarnings = FALSE)
  writeLines(json_encode(fixture), file.path(dir, paste0(case, '.json')), useBytes = TRUE)
}
# All input data are explicit deterministic arithmetic sequences, not random samples.
for (i in seq_len(12L)) {
  x <- seq_len(12L) - 6.5
  y <- 3 + i / 7 + (1.25 + i / 20) * x + rep(c(-1, 0.5, 0.25, 0.25), 3)
  fit <- lm(y ~ x)
  co <- coef(summary(fit))
  write_case('general.reg.ols', sprintf('ols_%02d', i), list(x = x, y = y),
             list(y = I('y'), x = I('x')), list(intercept = TRUE),
             list(intercept = unname(co[1, 1]), slope = unname(co[2, 1]),
                  intercept_se = unname(co[1, 2]), slope_se = unname(co[2, 2]),
                  residual_df = unname(df.residual(fit)), r_squared = unname(summary(fit)$r.squared)))

  z <- c(2, 4, 5, 7, 8, 9, 10, 12) + i / 10
  t <- t.test(z, mu = 5, alternative = 'two.sided', conf.level = 0.95)
  write_case('general.ttest.one_sample', sprintf('ttest_%02d', i), list(z = z),
             list(variables = I('z')), list(mu = 5, alternative = 'two.sided', confidence = 0.95),
             list(mean = unname(t$estimate), statistic = unname(t$statistic),
                  df = unname(t$parameter), p_value = t$p.value,
                  ci_lower = unname(t$conf.int[1]), ci_upper = unname(t$conf.int[2])))

  group <- rep(c('a', 'b', 'c'), each = 5L)
  value <- rep(c(2, 4, 5, 6, 8), 3L) + rep(c(0, i / 5, i / 3), each = 5L)
  fit_aov <- aov(value ~ factor(group))
  an <- summary(fit_aov)[[1L]]
  write_case('general.anova.oneway', sprintf('anova_%02d', i),
             list(group = group, value = value), list(dependent = I('value'), group = I('group')),
             list(na_action = 'fail'), list(f_statistic = unname(an[['F value']][1]),
                          df_between = unname(an[['Df']][1]), df_within = unname(an[['Df']][2]),
                          p_value = unname(an[['Pr(>F)']][1])))
}
cat('Generated 36 base-R fixtures in', out, '\n')
