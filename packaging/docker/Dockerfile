FROM alpine/git:v2.56.1
ARG TARGETARCH
ENV QUINJET_CONTAINER_IMAGE=pulkitxm/quinjet \
    HOME=/tmp \
    COLORTERM=truecolor
COPY gitconfig /etc/gitconfig
COPY linux-${TARGETARCH}/quinjet /usr/local/bin/quinjet
USER 1000:1000
WORKDIR /repo
ENTRYPOINT ["/usr/local/bin/quinjet"]
