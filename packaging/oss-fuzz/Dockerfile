# OSS-Fuzz build image for pacwiz (goes to projects/pacwiz/ in google/oss-fuzz)
FROM gcr.io/oss-fuzz-base/base-builder-rust
RUN git clone --depth 1 https://github.com/rootcoder007/pacwiz pacwiz
WORKDIR pacwiz
COPY build.sh $SRC/
