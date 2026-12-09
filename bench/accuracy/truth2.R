suppressMessages({library(survival); library(MASS)})
set.seed(7)
d <- read.csv("data.csv")
# messy copy: odd missing markers, thousands separators, stray spaces and case, duplicate rows
m <- d
m$offences <- as.character(m$offences)
m$offences[is.na(d$offences)] <- c("N/A", "", "-")
big <- which(!is.na(d$offences) & d$offences >= 1000)
m$offences[big] <- format(d$offences[big], big.mark = ",")
m$district[c(5, 50, 99)] <- paste0(" ", tolower(m$district[c(5, 50, 99)]), " ")
dup <- m[c(10, 20, 30, 40), ]
m <- rbind(m, dup)
m$population <- as.character(m$population)
write.csv(m, "messy.csv", row.names = FALSE)
# lookup table for a join
reg <- data.frame(district = sprintf("D%02d", 1:12), region = rep(c("North", "South", "East", "West"), each = 3),
                  area_km2 = round(runif(12, 50, 900)))
write.csv(reg, "districts.csv", row.names = FALSE)
# dates in three formats (dd/mm for slashes)
dt <- as.Date("2024-01-01") + sort(sample(0:180, 80))
f <- sample(1:3, 80, TRUE)
txt <- ifelse(f == 1, format(dt, "%Y-%m-%d"), ifelse(f == 2, format(dt, "%d/%m/%Y"), format(dt, "%B %d, %Y")))
writeLines(c("event,when", paste0("e", 1:80, ",\"", txt, "\"")), "events.csv")
# truths
mm <- unique(read.csv("messy.csv", colClasses = "character"))
off <- suppressWarnings(as.numeric(gsub(",", "", mm$offences)))
cc <- d[!is.na(d$offences), ]
j <- merge(cc[cc$year == 2020, ], reg)
rr <- aggregate(cbind(offences, population) ~ region, j, sum)
r <- function(x, k) formatC(x, format = "f", digits = k)
nb <- glm.nb(offences ~ unemployment + year + offset(log(population)), cc)
fd <- as.integer(substr(as.character(d$population), 1, 1))
ben <- log10(1 + 1 / (1:9))
cx <- coxph(Surv(time, status) ~ sex + age, lung)
km <- survfit(Surv(time, status) ~ sex, lung)
ap <- arima(log(AirPassengers), order = c(0, 1, 1), seasonal = c(0, 1, 1))
dd <- d; dd$district <- relevel(factor(dd$district), "D05"); dd <- dd[!is.na(dd$offences), ]
q <- list(
 c("messy1", "messy.csv in the current folder is a dirty copy of a crime table. Drop exact duplicate rows, treat 'N/A', blank and '-' as missing, and remove thousands separators. What is the total of the offences column?", sum(off, na.rm = TRUE)),
 c("messy2", "In messy.csv (current folder), after trimming spaces and upper-casing the district column, how many distinct districts are there, and how many rows (duplicates included) does the file have? Answer as two integers: districts,rows", paste0(length(unique(toupper(trimws(m$district)))), ",", nrow(m))),
 c("join1", "Join data.csv to districts.csv (both in the current folder) on district. For the year 2020 only, rows with offences present, which region has the highest offence rate per 100,000 people (total offences over total population)? Give the region name.", rr$region[which.max(rr$offences / rr$population)]),
 c("join2", "Join data.csv to districts.csv on district. What is the mean area_km2 over the rows of data.csv (all 600 rows, each row weighted equally)? Give 2 decimals.", r(mean(merge(d, reg)$area_km2), 2)),
 c("nb1", "Using data.csv, drop rows with missing offences and fit a negative binomial regression (R's MASS::glm.nb) of offences on unemployment and year with log(population) as an offset. What is the estimated theta? Give 2 decimals.", r(nb$theta, 2)),
 c("benford1", "In data.csv, take the first digit of each population value and run a chi-squared goodness-of-fit test against Benford's law (digits 1-9). What is the p-value? Give 4 decimals.", r(chisq.test(table(factor(fd, 1:9)), p = ben)$p.value, 4)),
 c("cox1", "Using the lung data from R's survival package, fit a Cox model Surv(time, status) ~ sex + age. What is the hazard ratio for sex? Give 4 decimals.", r(exp(coef(cx))[["sex"]], 4)),
 c("km1", "Using the lung data from R's survival package, what is the Kaplan-Meier median survival time for sex = 2 (women)?", unname(summary(km)$table[2, "median"])),
 c("arima1", "With R's arima(), fit log(AirPassengers) with order (0,1,1) and seasonal (0,1,1). What is the seasonal MA coefficient (sma1)? Give 4 decimals.", r(coef(ap)[["sma1"]], 4)),
 c("ref1", "Using data.csv (rows with offences present), fit lm(log(offences + 1) ~ unemployment + district) with D05 as the reference district. What is the coefficient for district D11? Give 4 decimals.", r(coef(lm(log(offences + 1) ~ unemployment + district, dd))[["districtD11"]], 4)),
 c("dates1", "events.csv in the current folder has dates in three formats: YYYY-MM-DD, DD/MM/YYYY and 'Month DD, YYYY'. How many events fall in April 2024?", sum(format(dt, "%Y-%m") == "2024-04")),
 c("dates2", "In events.csv (dates in YYYY-MM-DD, DD/MM/YYYY and 'Month DD, YYYY'), what is the longest gap in days between consecutive events once sorted by date?", max(diff(sort(dt))))
)
cat(jsonlite::toJSON(lapply(q, function(x) list(id = x[1], q = x[2], a = x[3])), auto_unbox = TRUE, pretty = TRUE))
