# OSS-Fuzz build image for pacwiz (goes to projects/pacwiz/ in google/oss-fuzz)
# pinned (Scorecard), moved forward by Dependabot; OSS-Fuzz itself builds from the tag
FROM gcr.io/oss-fuzz-base/base-builder-rust@sha256:d00c92d66544aff1f020219c68ea9c5fabfd1dce786b4a7fefe1a3672d14ebff
RUN git clone --depth 1 https://github.com/rootcoder007/pacwiz pacwiz
WORKDIR pacwiz
COPY build.sh $SRC/
