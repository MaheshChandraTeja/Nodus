
FROM alpine:3.19

RUN apk add --no-cache vsftpd && \
    adduser -D -h /home/ftpuser ftpuser && echo "ftpuser:ftpuser" | chpasswd && \
    mkdir -p /home/ftpuser/data && chown -R ftpuser:ftpuser /home/ftpuser


RUN printf "listen=YES\n\
listen_ipv6=NO\n\
anonymous_enable=NO\n\
local_enable=YES\n\
write_enable=YES\n\
local_umask=022\n\
dirmessage_enable=YES\n\
use_localtime=YES\n\
xferlog_enable=YES\n\
connect_from_port_20=YES\n\
pam_service_name=vsftpd\n\
secure_chroot_dir=/var/run/vsftpd/empty\n\
rsa_cert_file=/etc/ssl/certs/ssl-cert-snakeoil.pem\n\
rsa_private_key_file=/etc/ssl/private/ssl-cert-snakeoil.key\n\
ssl_enable=NO\n\
pasv_enable=YES\n\
pasv_min_port=30000\n\
pasv_max_port=30009\n\
chroot_local_user=YES\n" > /etc/vsftpd/vsftpd.conf

EXPOSE 21 30000-30009
VOLUME ["/home/ftpuser/data"]

CMD ["/usr/sbin/vsftpd", "/etc/vsftpd/vsftpd.conf"]
