FROM alpine/git:v2.56.1
ARG TARGETARCH
ENV QUINJET_CONTAINER_IMAGE=pulkitxm/quinjet \
    GIT_CONFIG_COUNT=1 \
    GIT_CONFIG_KEY_0=safe.directory \
    GIT_CONFIG_VALUE_0=* \
    COLORTERM=truecolor
COPY linux-${TARGETARCH}/quinjet /usr/local/bin/quinjet
WORKDIR /repo
ENTRYPOINT ["/usr/local/bin/quinjet"]
