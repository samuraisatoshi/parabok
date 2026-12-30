FROM scratch
ARG TARGETOS=linux
ARG TARGETARCH
LABEL org.opencontainers.image.title="Parabok" \
      org.opencontainers.image.description="Hypothesis graph and Pareto frontier outside Git for coding agents" \
      org.opencontainers.image.url="https://github.com/samuraisatoshi/parabok" \
      org.opencontainers.image.source="https://github.com/samuraisatoshi/parabok" \
      org.opencontainers.image.licenses="AGPL-3.0-only"
COPY ${TARGETOS}/${TARGETARCH}/parabok /parabok
COPY LICENSE /LICENSE
COPY NOTICE /NOTICE
COPY THIRD-PARTY-NOTICES /THIRD-PARTY-NOTICES
ENTRYPOINT ["/parabok"]
CMD ["mcp"]
