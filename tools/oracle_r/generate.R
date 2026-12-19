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
  if (inherits(x, 'json_object')) return('{}')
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
  if (is.numeric(x) && is.finite(x)) {
    encoded <- sprintf('%.17g', x)
    if (grepl('^[+-]?[0-9]+$', encoded)) encoded <- paste0(encoded, '.0')
    return(encoded)
  }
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
             list(variables = I('z')), structure(list(), class = 'json_object'),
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
             list(variables = I('z')), structure(list(), class = 'json_object'),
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
# Coverage references for the remaining implemented catalog methods. These
# deterministic cases are independent base-R calculations, not Rust outputs.
frequency_x <- c('low', 'high', 'mid', 'low', 'mid', 'high', 'low', 'mid', 'high', 'high', 'low', 'mid')
frequency_counts <- as.numeric(table(factor(frequency_x, levels = c('high', 'low', 'mid'))))
write_case('general.descriptives.frequencies', 'frequency_01', list(x = frequency_x),
           list(variables = I('x')), structure(list(), class = 'json_object'),
           list(frequency_1 = frequency_counts[1], frequency_2 = frequency_counts[2],
                frequency_3 = frequency_counts[3]))

normal_x <- c(-2.4, -1.8, -1.5, -1.2, -0.9, -0.7, -0.5, -0.3, -0.1, 0.1, 0.3, 0.5,
              0.7, 0.9, 1.1, 1.3, 1.6, 2.1, 2.7, 3.4)
normality_statistics <- function(x) {
  n <- length(x); x <- sort(x); s <- sd(x); z <- (x - mean(x)) / s
  i <- seq_len(n); p <- pnorm(z)
  raw <- -n - sum((2 * i - 1) * (log(p) + log1p(-rev(p))) / n)
  a2 <- raw * (1 + 0.75 / n + 2.25 / n^2)
  p_ad <- if (a2 < 0.2) 1 - exp(-13.436 + 101.14*a2 - 223.73*a2^2) else if (a2 < 0.34) 1 - exp(-8.318 + 42.796*a2 - 59.938*a2^2) else if (a2 < 0.6) exp(0.9177 - 4.279*a2 - 1.38*a2^2) else exp(1.2937 - 5.709*a2 + 0.0186*a2^2)
  d <- max(seq_len(n)/n - pnorm(z), pnorm(z) - (seq_len(n)-1)/n)
  list(ad_statistic = a2, ad_p_value = p_ad, lilliefors_statistic = d)
}
normality <- normality_statistics(normal_x)
write_case('general.assumptions.anderson_darling', 'anderson_darling_01', list(x = normal_x),
           list(variables = I('x')), list(na_action = 'fail'),
           list(statistic = normality$ad_statistic, p_value = normality$ad_p_value,
                n = length(normal_x), missing = 0))
# Lilliefors p-value is interpolated from published finite-sample critical values
# by CORE; the reference fixture checks the independent statistic and count.
write_case('general.assumptions.ks_lilliefors', 'lilliefors_01', list(x = normal_x),
           list(variables = I('x')), list(na_action = 'fail'),
           list(statistic = normality$lilliefors_statistic, n = length(normal_x), missing = 0))

group <- rep(c('A', 'B', 'C'), each = 8)
variance_x <- c(2, 3, 4, 5, 6, 7, 8, 9, 2, 3, 4, 5, 6, 7, 8, 9,
                1, 2, 4, 5, 7, 8, 10, 12)
variance_test <- function(x, g, center = c('mean', 'median')) {
  center <- match.arg(center)
  centers <- tapply(x, g, if (center == 'mean') mean else median)
  deviations <- abs(x - centers[as.character(g)])
  fit <- anova(lm(deviations ~ factor(g)))
  c(statistic = fit$`F value`[1], df1 = fit$Df[1], df2 = fit$Df[2], p_value = fit$`Pr(>F)`[1])
}
bf <- variance_test(variance_x, group, 'median')
write_case('general.assumptions.brown_forsythe', 'brown_forsythe_01',
           list(group = group, x = variance_x), list(variables = I('x'), groups = I('group')),
           list(na_action = 'fail'), c(as.list(bf), list(n = length(variance_x), missing = 0)))
lev <- variance_test(variance_x, group, 'mean')
write_case('general.assumptions.levene', 'levene_01',
           list(group = group, x = variance_x), list(variables = I('x'), groups = I('group')),
           list(center = 'mean', na_action = 'fail'), c(as.list(lev), list(n = length(variance_x), missing = 0)))

first <- rep(c('no', 'yes'), each = 12)
second <- c('no','no','no','yes','no','no','yes','yes','no','yes','yes','yes',
            'no','no','yes','yes','no','yes','yes','yes','no','yes','yes','yes')
mcn <- mcnemar.test(table(first, second), correct = TRUE)
write_case('general.crosstabs.mcnemar', 'mcnemar_01', list(first = first, second = second),
           list(first = I('first'), second = I('second')),
           list(exact = FALSE, continuity = TRUE, na_action = 'omit'),
           list(statistic = unname(mcn$statistic), df = unname(mcn$parameter), p_value = mcn$p.value,
                n = length(first), discordant = sum(first != second)))

cochran_x <- matrix(c(1,1,0, 1,0,0, 0,1,0, 1,1,1, 0,0,0, 1,0,1,
                      0,1,1, 1,1,0, 0,0,1, 1,0,0, 0,1,0, 1,1,1), ncol = 3, byrow = TRUE)
cochran_cols <- lapply(seq_len(3), function(j) factor(cochran_x[, j], levels = c(0,1), labels = c('no','yes')))
cochran_q <- function(m) {
  k <- ncol(m); n <- nrow(m); totals <- colSums(m); rows <- rowSums(m)
  q <- (k-1) * (k*sum(totals^2) - sum(totals)^2) / (k*sum(rows) - sum(rows^2))
  c(statistic = q, df = k-1, p_value = pchisq(q, k-1, lower.tail = FALSE))
}
q <- cochran_q(cochran_x)
write_case('general.crosstabs.cochran_q', 'cochran_q_01',
           list(c1 = as.character(cochran_cols[[1]]), c2 = as.character(cochran_cols[[2]]), c3 = as.character(cochran_cols[[3]])),
           list(variables = c('c1', 'c2', 'c3')), list(na_action = 'omit'),
           c(as.list(q), list(n = nrow(cochran_x), complete_rows = nrow(cochran_x), missing = 0,
                              conditions = ncol(cochran_x))))

strata <- rep(c('s1','s2','s3'), each = 8)
row_case <- rep(c('case','control'), each = 4, times = 3)
col_case <- c('yes','yes','no','no','yes','no','yes','no',
              'yes','yes','no','no','yes','yes','no','no',
              'yes','no','yes','no','yes','yes','no','no')
mh <- mantelhaen.test(table(row_case, col_case, strata), correct = TRUE)
write_case('general.crosstabs.mantel_haenszel', 'mantel_haenszel_01',
           list(rows = row_case, columns = col_case, strata = strata),
           list(rows = I('rows'), columns = I('columns'), strata = I('strata')),
           list(continuity = TRUE, na_action = 'omit'),
           list(statistic = unname(mh$statistic), df = unname(mh$parameter), p_value = mh$p.value,
                common_odds_ratio = unname(mh$estimate), n = length(row_case), strata = 3))

rating_a <- c('a','a','a','b','b','b','c','c','c','a','b','c','a','b','c','a','b','c')
rating_b <- c('a','a','b','b','b','c','c','c','b','a','b','c','a','c','c','b','b','c')
rating_table <- table(rating_a, rating_b)
observed <- sum(diag(rating_table)) / sum(rating_table)
expected_agreement <- sum(rowSums(rating_table) * colSums(rating_table)) / sum(rating_table)^2
kappa <- (observed - expected_agreement) / (1 - expected_agreement)
write_case('general.crosstabs.cohens_kappa', 'cohens_kappa_01',
           list(first = rating_a, second = rating_b), list(first = I('first'), second = I('second')),
           list(weighting = 'none', na_action = 'omit'),
           list(n = length(rating_a), observed_agreement = observed,
                chance_agreement = expected_agreement, kappa = kappa))

row_factor <- c(rep('r1', 12), rep('r2', 12))
column_factor <- c(rep(c('c1','c2','c3'), times = c(6,4,2)),
                   rep(c('c1','c2','c3'), times = c(2,4,6)))
association_table <- table(row_factor, column_factor)
association <- suppressWarnings(chisq.test(association_table, correct = FALSE))
write_case('general.crosstabs.association', 'association_01',
           list(rows = row_factor, columns = column_factor),
           list(rows = I('rows'), columns = I('columns')), structure(list(), class = 'json_object'),
           list(pearson_statistic = unname(association$statistic), pearson_df = unname(association$parameter),
                pearson_p_value = association$p.value))

factor_a <- rep(c('a1','a2'), each = 12)
factor_b <- rep(rep(c('b1','b2','b3'), each = 4), times = 2)
y <- c(4,5,6,7, 5,6,7,8, 7,8,9,10, 6,7,8,9, 8,9,10,11, 10,11,12,13)
two_way <- anova(lm(y ~ factor(factor_a) * factor(factor_b)))
write_case('general.anova.twoway', 'anova_twoway_01',
           list(a = factor_a, b = factor_b, y = y),
           list(dependent = I('y'), factor_a = I('a'), factor_b = I('b')),
           list(na_action = 'fail'),
           list(factor_a_f = two_way$`F value`[1], factor_b_f = two_way$`F value`[2],
                interaction_f = two_way$`F value`[3]))

# Focused base-R references for the two active multivariate methods.
ancova_group <- factor(rep(c('A', 'B'), each = 4), levels = c('A', 'B'))
ancova_x <- rep(0:3, times = 2)
ancova_noise <- rep(c(1, -1, -1, 1), times = 2)
ancova_y <- 10 + 3 * (ancova_group == 'B') + 2 * ancova_x + ancova_noise
ancova_data <- data.frame(group = ancova_group, x = ancova_x, outcome = ancova_y)
ancova_reduced <- lm(outcome ~ x, data = ancova_data)
ancova_full <- lm(outcome ~ group + x, data = ancova_data)
ancova_test <- anova(ancova_reduced, ancova_full)
ancova_ss <- ancova_test$`Sum of Sq`[2]
ancova_f <- ancova_test$F[2]
ancova_p <- ancova_test$`Pr(>F)`[2]
write_case('general.anova.ancova', 'ancova_01',
           list(group = as.character(ancova_group), x = ancova_x, outcome = ancova_y),
           list(dependent = I('outcome'), group = I('group'), covariates = I('x')),
           list(na_action = 'fail'),
           list(factor_df_effect = ancova_test$Df[2], factor_df_error = df.residual(ancova_full),
                factor_sum_squares = ancova_ss, factor_f_statistic = ancova_f,
                factor_p_value = ancova_p, partial_eta_squared = ancova_ss / (ancova_ss + sum(residuals(ancova_full)^2))))

manova_group <- factor(rep(c('A', 'B'), each = 4), levels = c('A', 'B'))
manova_first <- c(0, 1, 0, 1, 2, 3, 2, 3)
manova_second <- c(0, 0, 1, 1, 1, 1, 2, 2)
manova_data <- data.frame(group = manova_group, first = manova_first, second = manova_second)
manova_fit <- manova(cbind(first, second) ~ group, data = manova_data)
manova_stats <- summary(manova_fit, test = 'Pillai')$stats[1, ]
write_case('general.anova.manova', 'manova_01',
           list(group = as.character(manova_group), first = manova_first, second = manova_second),
           list(dependents = c('first', 'second'), group = I('group')),
           list(na_action = 'fail'),
           list(pillai_trace = unname(manova_stats[['Pillai']]),
                approx_f = unname(manova_stats[['approx F']]),
                df_effect = unname(manova_stats[['num Df']]),
                df_error = unname(manova_stats[['den Df']]),
                p_value = unname(manova_stats[['Pr(>F)']]), n = nrow(manova_data)))

# One exact, balanced two-group design gives a single family comparison for
# each post-hoc method. All expected values are calculated with base R; no
# engine output or stored constants are used as the oracle source.
posthoc_group <- factor(rep(c('A', 'B'), each = 3L), levels = c('A', 'B'))
posthoc_outcome <- c(1, 2, 3, 3, 4, 5)
posthoc_data <- data.frame(group = posthoc_group, outcome = posthoc_outcome)
posthoc_fit <- aov(outcome ~ group, data = posthoc_data)
posthoc_df <- df.residual(posthoc_fit)
posthoc_mse <- sum(residuals(posthoc_fit)^2) / posthoc_df
posthoc_n <- as.numeric(table(posthoc_group))
posthoc_difference <- mean(posthoc_outcome[posthoc_group == 'A']) -
  mean(posthoc_outcome[posthoc_group == 'B'])
posthoc_m <- choose(nlevels(posthoc_group), 2L)
posthoc_tukey_se <- sqrt((posthoc_mse / 2) * (1 / posthoc_n[1] + 1 / posthoc_n[2]))
posthoc_tukey_stat <- abs(posthoc_difference) / posthoc_tukey_se
write_case('general.posthoc.tukey', 'tukey_01',
           list(group = as.character(posthoc_group), outcome = posthoc_outcome),
           list(dependent = I('outcome'), group = I('group')),
           list(alpha = 0.05, na_action = 'fail'),
           list(difference = posthoc_difference, se = posthoc_tukey_se,
                statistic = posthoc_tukey_stat))

posthoc_bonf_se <- sqrt(posthoc_mse * (1 / posthoc_n[1] + 1 / posthoc_n[2]))
posthoc_bonf_stat <- abs(posthoc_difference) / posthoc_bonf_se
posthoc_bonf_p <- min(1, posthoc_m * 2 * pt(-posthoc_bonf_stat, df = posthoc_df))
posthoc_bonf_critical <- qt(1 - 0.05 / (2 * posthoc_m), df = posthoc_df)
write_case('general.posthoc.bonferroni', 'bonferroni_01',
           list(group = as.character(posthoc_group), outcome = posthoc_outcome),
           list(dependent = I('outcome'), group = I('group')),
           list(alpha = 0.05, na_action = 'fail'),
           list(difference = posthoc_difference, se = posthoc_bonf_se,
                lower = posthoc_difference - posthoc_bonf_critical * posthoc_bonf_se,
                upper = posthoc_difference + posthoc_bonf_critical * posthoc_bonf_se,
                statistic = posthoc_bonf_stat, p_adjusted = posthoc_bonf_p))

cat('Generated 231 base-R fixtures in', out, '\n')
