# OSS-Fuzz build image for pacwiz (goes to projects/pacwiz/ in google/oss-fuzz)
# pinned (Scorecard), moved forward by Dependabot; OSS-Fuzz itself builds from the tag
FROM gcr.io/oss-fuzz-base/base-builder-rust@sha256:7fc5f87fad79a719bbc25b759cfb0db7a36b0c0425918cd084c8c854c528e07f
RUN git clone --depth 1 https://github.com/rootcoder007/pacwiz pacwiz
WORKDIR pacwiz
COPY build.sh $SRC/
