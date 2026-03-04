
FROM alpine:3.19

RUN apk add --no-cache openssh && \
    adduser -D sftpuser && echo "sftpuser:sftpuser" | chpasswd && \
    mkdir -p /home/sftpuser && chown root:root /home/sftpuser && chmod 755 /home/sftpuser && \
    mkdir -p /home/sftpuser/upload && chown -R sftpuser:sftpuser /home/sftpuser/upload && \
    ssh-keygen -A && \
    printf "Subsystem sftp internal-sftp\n\
Match User sftpuser\n\
  ChrootDirectory /home/sftpuser\n\
  ForceCommand internal-sftp\n\
  X11Forwarding no\n\
  AllowTcpForwarding no\n" >> /etc/ssh/sshd_config

EXPOSE 22
VOLUME ["/home/sftpuser/upload"]

CMD ["/usr/sbin/sshd", "-D", "-e"]
