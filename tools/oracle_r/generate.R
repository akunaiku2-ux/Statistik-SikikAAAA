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
                  expected = expected, tolerance = list(abs = 1e-10, rel = 0),
                  r_session_info = info, seed = seed)
  dir <- file.path(out, id)
  dir.create(dir, recursive = TRUE, showWarnings = FALSE)
  writeLines(json_encode(fixture), file.path(dir, paste0(case, '.json')), useBytes = TRUE)
}
# All input data are explicit deterministic arithmetic sequences, not random samples.
for (i in seq_len(12L)) {
  # Numeric summary: type-7 quartiles, sample SD and explicit system missings.
  summary_values <- c(-7, -2, -2, 0, 1, 3, 6, 10, 15)[seq_len(5L + (i %% 5L))] + i / 8
  if (i %% 2L == 0L) summary_values <- append(summary_values, NA_real_, after = 2L)
  present <- summary_values[!is.na(summary_values)]
  quartiles <- unname(quantile(present, probs = c(.25, .5, .75), type = 7))
  summary_n <- length(present)
  summary_mean <- mean(present)
  summary_sd <- sd(present)
  summary_deviations <- present - summary_mean
  summary_m2 <- mean(summary_deviations^2)
  summary_m3 <- mean(summary_deviations^3)
  summary_m4 <- mean(summary_deviations^4)
  summary_g1 <- summary_m3 / summary_m2^1.5
  summary_g2 <- summary_m4 / summary_m2^2 - 3
  summary_skewness <- summary_g1 * sqrt(summary_n * (summary_n - 1)) / (summary_n - 2)
  summary_excess_kurtosis <- ((summary_n + 1) * summary_g2 + 6) * (summary_n - 1) /
    ((summary_n - 2) * (summary_n - 3))
  summary_skewness_se <- sqrt(6 * summary_n * (summary_n - 1) /
    ((summary_n - 2) * (summary_n + 1) * (summary_n + 3)))
  summary_kurtosis_se <- sqrt(24 * summary_n * (summary_n - 1)^2 /
    ((summary_n - 3) * (summary_n - 2) * (summary_n + 3) * (summary_n + 5)))
  summary_ci <- unname(t.test(present, conf.level = 0.95)$conf.int)
  summary_json <- lapply(summary_values, function(v) if (is.na(v)) NULL else v)
  write_case('general.descriptives.summary', sprintf('summary_%02d', i), list(z = summary_json),
             list(variables = I('z')), structure(list(), names = character()),
             list(n = summary_n, missing = sum(is.na(summary_values)),
                  mean = summary_mean, sample_std_dev = summary_sd,
                  standard_error_mean = summary_sd / sqrt(summary_n),
                  min = min(present), q1 = quartiles[1], median = quartiles[2],
                  q3 = quartiles[3], max = max(present), iqr = quartiles[3] - quartiles[1],
                  skewness = summary_skewness, excess_kurtosis = summary_excess_kurtosis,
                  standard_error_skewness = summary_skewness_se,
                  standard_error_excess_kurtosis = summary_kurtosis_se,
                  mean_ci_95_lower = summary_ci[1], mean_ci_95_upper = summary_ci[2]))

  # Exploratory descriptives use the same base-R basic statistics plus
  # adjusted Fisher-Pearson type-2 moments and a Student-t mean interval.
  explore_values <- c(-4, -1, -1, 0, 2, 3, 8, 13, 21, 34)[seq_len(6L + (i %% 4L))] + i / 10
  if (i %% 3L == 0L) explore_values <- append(explore_values, NA_real_, after = 2L)
  explore_present <- explore_values[!is.na(explore_values)]
  explore_n <- length(explore_present)
  explore_mean <- mean(explore_present)
  explore_deviations <- explore_present - explore_mean
  explore_m2 <- sum(explore_deviations^2) / explore_n
  explore_m3 <- sum(explore_deviations^3) / explore_n
  explore_m4 <- sum(explore_deviations^4) / explore_n
  explore_g1 <- explore_m3 / explore_m2^1.5
  explore_g2 <- explore_m4 / explore_m2^2 - 3
  explore_skewness <- explore_g1 * sqrt(explore_n * (explore_n - 1)) / (explore_n - 2)
  explore_kurtosis <- ((explore_n + 1) * explore_g2 + 6) * (explore_n - 1) /
    ((explore_n - 2) * (explore_n - 3))
  explore_skewness_se <- sqrt(6 * explore_n * (explore_n - 1) /
    ((explore_n - 2) * (explore_n + 1) * (explore_n + 3)))
  explore_kurtosis_se <- sqrt(24 * explore_n * (explore_n - 1)^2 /
    ((explore_n - 3) * (explore_n - 2) * (explore_n + 3) * (explore_n + 5)))
  explore_quartiles <- unname(quantile(explore_present, probs = c(.25, .5, .75), type = 7))
  explore_ci <- unname(t.test(explore_present, conf.level = 0.95)$conf.int)
  explore_json <- lapply(explore_values, function(v) if (is.na(v)) NULL else v)
  write_case('general.descriptives.explore', sprintf('explore_%02d', i), list(z = explore_json),
             list(variables = I('z')), structure(list(), names = character()),
             list(n = explore_n, missing = sum(is.na(explore_values)),
                  mean = explore_mean, sample_std_dev = sd(explore_present),
                  standard_error_mean = sd(explore_present) / sqrt(explore_n),
                  min = min(explore_present), q1 = explore_quartiles[1],
                  median = explore_quartiles[2], q3 = explore_quartiles[3],
                  max = max(explore_present), iqr = explore_quartiles[3] - explore_quartiles[1],
                  skewness = explore_skewness, kurtosis = explore_kurtosis,
                  skewness_standard_error = explore_skewness_se,
                  kurtosis_standard_error = explore_kurtosis_se,
                  mean_ci95_low = explore_ci[1], mean_ci95_high = explore_ci[2]))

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

  a <- c(4, 5, 6, 8, 10, 11, 13, 14) + i / 10
  b <- c(2, 3, 5, 6, 6, 7, 9, 11) + i / 20
  welch <- t.test(a, b, var.equal = FALSE, alternative = 'two.sided')
  write_case('general.ttest.independent', sprintf('welch_%02d', i), list(a = a, b = b),
             list(group_a = I('a'), group_b = I('b')),
             list(var_equal = FALSE, alternative = 'two.sided'),
             list(mean_a = unname(welch$estimate[1]), mean_b = unname(welch$estimate[2]),
                  statistic = unname(welch$statistic), df = unname(welch$parameter),
                  p_value = welch$p.value, ci_lower = unname(welch$conf.int[1]),
                  ci_upper = unname(welch$conf.int[2])))

  paired <- t.test(a, b, paired = TRUE, alternative = 'two.sided')
  write_case('general.ttest.paired', sprintf('paired_%02d', i), list(a = a, b = b),
             list(first = I('a'), second = I('b')), list(alternative = 'two.sided'),
             list(mean_difference = unname(paired$estimate), statistic = unname(paired$statistic),
                  df = unname(paired$parameter), p_value = paired$p.value,
                  ci_lower = unname(paired$conf.int[1]), ci_upper = unname(paired$conf.int[2])))

  u <- seq_len(12L) - 6.5
  v <- 0.7 * u + rep(c(-2, 1, 2, -1), 3) + i / 20
  correlation <- cor.test(u, v, method = 'pearson', alternative = 'two.sided')
  write_case('general.corr.pearson', sprintf('pearson_%02d', i), list(u = u, v = v),
             list(variables = c('u', 'v')), list(alternative = 'two.sided'),
             list(correlation = unname(correlation$estimate), statistic = unname(correlation$statistic),
                  df = unname(correlation$parameter), p_value = correlation$p.value,
                  ci_lower = unname(correlation$conf.int[1]), ci_upper = unname(correlation$conf.int[2])))

  rank_x <- c(1, 2, 2, 4, 5, 6, 7, 7, 9, 10, 11, 12)
  rank_y <- c(2, 1, 3, 5, 4, 7, 6, 8, 10, 9, 12, 11) +
    (i %% 4) * c(0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0.4)
  spearman <- suppressWarnings(cor.test(rank_x, rank_y, method = 'spearman', exact = FALSE,
                                        continuity = FALSE, alternative = 'two.sided'))
  write_case('general.corr.spearman', sprintf('spearman_%02d', i),
             list(x = rank_x, y = rank_y), list(variables = c('x', 'y')),
             list(exact = FALSE, continuity = FALSE, alternative = 'two.sided'),
             list(correlation = unname(spearman$estimate), statistic = unname(spearman$statistic),
                  p_value = spearman$p.value))
  kendall <- suppressWarnings(cor.test(rank_x, rank_y, method = 'kendall', exact = FALSE,
                                       continuity = FALSE, alternative = 'two.sided'))
  write_case('general.corr.kendall_tau_b', sprintf('kendall_%02d', i),
             list(x = rank_x, y = rank_y), list(variables = c('x', 'y')),
             list(exact = FALSE, continuity = FALSE, alternative = 'two.sided'),
             list(correlation = unname(kendall$estimate), statistic = unname(kendall$statistic),
                  p_value = kendall$p.value))
  normality_values <- c(-2.4, -1.7, -1.1, -0.6, -0.3, 0.0, 0.2, 0.4, 0.7, 1.0, 1.5, 2.5) +
    i / 50 * c(0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1)
  shapiro <- shapiro.test(normality_values)
  write_case('general.assumptions.shapiro_wilk', sprintf('shapiro_%02d', i),
             list(x = normality_values), list(variables = I('x')), list(na_action = 'fail'),
             list(statistic = unname(shapiro$statistic), p_value = shapiro$p.value))

  # Levene/Brown-Forsythe: base-R median-centered absolute deviations followed
  # by the classical one-way F test. This avoids a package-specific oracle.
  levene_base <- c(2, 4, 5, 6, 8)
  levene_group <- rep(c('a', 'b', 'c'), each = length(levene_base))
  levene_value <- c(levene_base,
                    1.3 * levene_base + i / 10,
                    (1.5 + i / 30) * levene_base + i / 5)
  levene_center <- ave(levene_value, levene_group, FUN = median)
  levene_fit <- aov(abs(levene_value - levene_center) ~ factor(levene_group))
  levene_an <- summary(levene_fit)[[1L]]
  write_case('general.assumptions.levene', sprintf('levene_%02d', i),
             list(group = levene_group, value = levene_value),
             list(variables = I('value'), groups = I('group')),
             list(center = 'median', na_action = 'omit'),
             list(statistic = unname(levene_an[['F value']][1]),
                  df1 = unname(levene_an[['Df']][1]),
                  df2 = unname(levene_an[['Df']][2]),
                  p_value = unname(levene_an[['Pr(>F)']][1])))

  group <- rep(c('a', 'b', 'c'), each = 5L)
  value <- rep(c(2, 4, 5, 6, 8), 3L) + rep(c(0, i / 5, i / 3), each = 5L)
  fit_aov <- aov(value ~ factor(group))
  an <- summary(fit_aov)[[1L]]
  write_case('general.anova.oneway', sprintf('anova_%02d', i),
             list(group = group, value = value), list(dependent = I('value'), group = I('group')),
             list(na_action = 'fail'), list(f_statistic = unname(an[['F value']][1]),
                          df_between = unname(an[['Df']][1]), df_within = unname(an[['Df']][2]),
                          p_value = unname(an[['Pr(>F)']][1])))

  # Pearson partial correlation with one control and residual degrees of freedom.
  control <- c(1, 3, 2, 5, 4, 6, 5, 8, 7, 10, 9, 11)
  partial_x <- seq_len(12L) + rep(c(-1, 0.5, 0, 0.5), 3) + i / 20
  partial_y <- 0.3 * partial_x + 0.8 * control + rep(c(1, -1, 0.25, -0.25), 3) + (i - 6) / 40 * c(0, 1, -1, 0, 2, -2, 1, 0, -1, 2, -2, 1)
  rx <- residuals(lm(partial_x ~ control))
  ry <- residuals(lm(partial_y ~ control))
  partial_r <- unname(cor(rx, ry, method = 'pearson'))
  partial_df <- length(rx) - 3L
  partial_t <- partial_r * sqrt(partial_df / (1 - partial_r^2))
  write_case('general.corr.partial', sprintf('partial_%02d', i),
             list(x = partial_x, y = partial_y, control = control),
             list(variables = c('x', 'y'), controls = I('control')),
             list(alternative = 'two.sided', method = 'pearson'),
             list(correlation = partial_r, statistic = partial_t, df = partial_df,
                  p_value = 2 * pt(-abs(partial_t), df = partial_df)))

  # Cronbach raw alpha from the sample covariance matrix; no standardization.
  item1 <- c(1, 2, 3, 2, 4, 3, 5, 4, 2, 5, 3, 4) + i / 100
  item2 <- c(2, 1, 3, 3, 5, 4, 4, 5, 2, 4, 3, 5) + (i - 6) / 30 * c(0, 1, -1, 0, 2, -2, 1, 0, -1, 2, -2, 1)
  item3 <- c(1, 3, 2, 4, 3, 5, 4, 5, 1, 4, 2, 3) + (i - 6) / 45 * c(1, 0, 1, -1, 0, -1, 2, -2, 1, 0, -1, 1)
  items <- cbind(item1, item2, item3)
  cov_items <- cov(items)
  alpha <- ncol(items) / (ncol(items) - 1) * (1 - sum(diag(cov_items)) / sum(cov_items))
  write_case('general.reliability.cronbach_alpha', sprintf('alpha_%02d', i),
             list(item1 = item1, item2 = item2, item3 = item3),
             list(items = c('item1', 'item2', 'item3')), list(standardized = FALSE),
             list(alpha = unname(alpha), n = nrow(items), n_items = ncol(items)))

  # Asymptotic rank tests; exact=FALSE and no continuity correction are explicit.
  mann <- suppressWarnings(wilcox.test(a, b, paired = FALSE, exact = FALSE, correct = FALSE))
  write_case('general.nonpar.mann_whitney', sprintf('mann_%02d', i), list(a = a, b = b),
             list(group_a = I('a'), group_b = I('b')),
             list(exact = FALSE, continuity = FALSE, alternative = 'two.sided'),
             list(statistic = unname(mann$statistic), p_value = mann$p.value))
  signed <- suppressWarnings(wilcox.test(a, b, paired = TRUE, exact = FALSE, correct = FALSE))
  write_case('general.nonpar.wilcoxon', sprintf('wilcoxon_%02d', i), list(a = a, b = b),
             list(first = I('a'), second = I('b')),
             list(exact = FALSE, continuity = FALSE, alternative = 'two.sided'),
             list(statistic = unname(signed$statistic), p_value = signed$p.value))

  kw <- kruskal.test(value ~ factor(group))
  write_case('general.nonpar.kruskal_wallis', sprintf('kruskal_%02d', i),
             list(group = group, value = value), list(dependent = I('value'), group = I('group')),
             list(na_action = 'fail'), list(statistic = unname(kw$statistic),
                  df = unname(kw$parameter), p_value = kw$p.value))
  bartlett_values <- rep(c(2, 4, 5, 6, 8), 3L) * rep(c(1, 1 + i / 30, 1 + i / 15), each = 5L)
  bartlett <- bartlett.test(bartlett_values ~ factor(group))
  write_case('general.assumptions.bartlett', sprintf('bartlett_%02d', i),
             list(group = group, value = bartlett_values), list(dependent = I('value'), group = I('group')),
             list(na_action = 'fail'), list(statistic = unname(bartlett$statistic),
                  df = unname(bartlett$parameter), p_value = bartlett$p.value))

  # PCA eigenvalues from standardized columns; component signs are not compared.
  pca <- prcomp(items, center = TRUE, scale. = TRUE)
  eigen <- pca$sdev^2
  write_case('general.dimred.pca', sprintf('pca_%02d', i),
             list(item1 = item1, item2 = item2, item3 = item3),
             list(variables = c('item1', 'item2', 'item3')),
             list(center = TRUE, scale = TRUE),
             list(eigen1 = unname(eigen[1]), eigen2 = unname(eigen[2]), eigen3 = unname(eigen[3]),
                  proportion1 = unname(eigen[1] / sum(eigen)),
                  proportion2 = unname(eigen[2] / sum(eigen)),
                  proportion3 = unname(eigen[3] / sum(eigen))))
}
cat('Generated 228 base-R fixtures in', out, '\n')
