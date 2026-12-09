set.seed(2026)
n <- 600
d <- data.frame(
  district = sample(sprintf("D%02d", 1:12), n, TRUE),
  year = sample(2015:2024, n, TRUE),
  population = round(runif(n, 20000, 250000)),
  unemployment = round(runif(n, 2, 14), 1)
)
d$offences <- rpois(n, d$population / 1e5 * exp(3.2 + 0.08 * d$unemployment + 0.02 * (d$year - 2015)))
d$offences[c(17, 230, 411)] <- NA
write.csv(d, "data.csv", row.names = FALSE)
cc <- d[!is.na(d$offences), ]
r <- function(x, k) formatC(x, format = "f", digits = k)
q <- list(
 c("mtcars1","In R's built-in mtcars data, what is the Pearson correlation between mpg and wt? Give 3 decimals.", r(cor(mtcars$mpg, mtcars$wt),3)),
 c("mtcars2","In R's mtcars, fit lm(mpg ~ wt + hp). What is the coefficient on wt? Give 3 decimals.", r(coef(lm(mpg~wt+hp,mtcars))[["wt"]],3)),
 c("mtcars3","In R's mtcars, fit a logistic regression glm(am ~ wt, family = binomial). What is the coefficient on wt? Give 3 decimals.", r(coef(glm(am~wt,binomial,mtcars))[["wt"]],3)),
 c("iris1","In R's iris data, what is the mean Petal.Length of the virginica species? Give 3 decimals.", r(mean(iris$Petal.Length[iris$Species=="virginica"]),3)),
 c("airq1","In R's airquality data, how many rows have no missing values?", sum(complete.cases(airquality))),
 c("tooth1","In R's ToothGrowth data, run a Welch two-sample t-test of len by supp. What is the p-value? Give 4 decimals.", r(t.test(len~supp,ToothGrowth)$p.value,4)),
 c("titanic1","In R's Titanic table, how many people survived in total?", sum(Titanic[,,,"Yes"])),
 c("chick1","In R's chickwts data, which feed has the highest mean weight? Give the feed name.", names(which.max(tapply(chickwts$weight,chickwts$feed,mean)))),
 c("quakes1","In R's quakes data, how many earthquakes have magnitude 5.5 or more?", sum(quakes$mag>=5.5)),
 c("precip1","In R's precip data, which city has the highest annual precipitation? Give the city name.", names(which.max(precip))),
 c("warp1","In R's warpbreaks data, fit a Poisson GLM breaks ~ wool + tension. What is the coefficient on tensionH? Give 4 decimals.", r(coef(glm(breaks~wool+tension,poisson,warpbreaks))[["tensionH"]],4)),
 c("cars1","In R's cars data, fit lm(dist ~ speed). What is the R-squared? Give 4 decimals.", r(summary(lm(dist~speed,cars))$r.squared,4)),
 c("csv1","The file data.csv in the current folder has columns district, year, population, unemployment, offences. How many rows have a missing offences value?", sum(is.na(d$offences))),
 c("csv2","Using data.csv in the current folder, which district has the highest total offences summed over all years (ignore missing values)? Give the district code.", names(which.max(tapply(cc$offences,cc$district,sum)))),
 c("csv3","Using data.csv in the current folder, compute the offence rate per 100,000 people for each row, then give the median rate across rows with offences present. Give 2 decimals.", r(median(cc$offences/cc$population*1e5),2)),
 c("csv4","Using data.csv in the current folder, fit a Poisson regression of offences on unemployment and year with log(population) as an offset, dropping rows with missing offences. What is the coefficient on unemployment? Give 4 decimals.", r(coef(glm(offences~unemployment+year+offset(log(population)),poisson,cc))[["unemployment"]],4)),
 c("csv5","Using data.csv in the current folder, what is the Spearman correlation between unemployment and offences (rows with offences present)? Give 3 decimals.", r(cor(cc$unemployment,cc$offences,method="spearman"),3)),
 c("csv6","Using data.csv in the current folder, how many distinct district-year combinations appear?", nrow(unique(d[,c("district","year")]))),
 c("math1","How many prime numbers are there below 1,000,000?", 78498),
 c("math2","What is the sum of the decimal digits of 100 factorial (100!)?", 648),
 c("math3","Compute the integral of exp(-x^2) from 0 to 2. Give 6 decimals.", r(integrate(function(x)exp(-x^2),0,2)$value,6)),
 c("stat1","What is the two-sided 95% critical value of Student's t distribution with 12 degrees of freedom? Give 4 decimals.", r(qt(.975,12),4)),
 c("stat2","For a binomial with n = 20 and p = 0.3, what is P(X >= 9)? Give 5 decimals.", r(pbinom(8,20,.3,lower.tail=FALSE),5)),
 c("stat3","A chi-squared test of independence on the 2x2 table [[12, 5], [7, 16]] without continuity correction: what is the p-value? Give 4 decimals.", r(chisq.test(matrix(c(12,7,5,16),2),correct=FALSE)$p.value,4))
)
cat(jsonlite::toJSON(lapply(q, function(x) list(id=x[1], q=x[2], a=x[3])), auto_unbox=TRUE, pretty=TRUE))
