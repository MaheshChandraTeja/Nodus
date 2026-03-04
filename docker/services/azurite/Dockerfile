FROM mcr.microsoft.com/azure-storage/azurite:latest
EXPOSE 10000 10001 10002
VOLUME ["/data"]
CMD ["azurite", "--blobHost", "0.0.0.0", "--queueHost", "0.0.0.0", "--tableHost", "0.0.0.0", "--location", "/data"]
