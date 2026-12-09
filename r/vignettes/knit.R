# Make pacwiz.Rmd from pacwiz.Rmd.orig, with the pacwiz program on PATH and
# a model reachable (the answers in it came from
# ollama:deepseek-v4.1-flash:cloud, through OLLAMA_HOST):
#   cd r/vignettes && OLLAMA_HOST=zeus:11434 Rscript knit.R
knitr::knit("pacwiz.Rmd.orig", "pacwiz.Rmd")
