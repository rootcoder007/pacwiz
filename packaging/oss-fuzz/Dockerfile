# OSS-Fuzz build image for pacwiz (goes to projects/pacwiz/ in google/oss-fuzz)
# pinned (Scorecard), moved forward by Dependabot; OSS-Fuzz itself builds from the tag
FROM gcr.io/oss-fuzz-base/base-builder-rust@sha256:51f55e3806c7f4d44e012d9bf054662428f58e68cfbf83c8d819cdef57fe08bd
RUN git clone --depth 1 https://github.com/rootcoder007/pacwiz pacwiz
WORKDIR pacwiz
COPY build.sh $SRC/
