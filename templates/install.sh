set -euo pipefail

echo "Installing mini PPA {{ base_url }}"

echo "Installing GPG key"
curl --fail --silent --show-error "{{ base_url }}/public.gpg" | gpg --dearmor | tee "/etc/apt/trusted.gpg.d/minippa.gpg" > /dev/null

echo "Installing APT sources file"
cat << EOF > /etc/apt/sources.list.d/minippa.sources
Types: deb
URIs: {{ base_url }}/
Suites: ./
Components:
Signed-By: /etc/apt/trusted.gpg.d/minippa.gpg
EOF
