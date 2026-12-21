# Deploy the trident.pink landing → front-primary:/var/www/html/trident.pink/
#
# the ssh alias front-primary logs in as root and the docroot belongs to the sites' user
# cyber: the remote side runs as cyber, so a deploy never changes the owner of a file.
#
#   nu scripts/deploy.nu
#
# the set (media/trident.pink.set.mp3) is not in git: it is a release asset.
# put it on the server once, the deploy never deletes it:
#   curl -L -o /tmp/set.mp3 https://github.com/cyberia-to/trident/releases/download/set-2026-09-17/trident.pink.set.mp3
#   rsync --rsync-path "sudo -u cyber rsync" /tmp/set.mp3 front-primary:/var/www/html/trident.pink/media/trident.pink.set.mp3

def main [] {
  let root = (
    if ($"($env.PWD)/index.html" | path exists) { $env.PWD }
    else { error make {msg: "run from trident/landing"} }
  )
  print "→ rsync → front-primary:/var/www/html/trident.pink/"
  ^ssh front-primary "sudo -u cyber mkdir -p /var/www/html/trident.pink"
  ^rsync -az --delete --rsync-path "sudo -u cyber rsync" --exclude ".git" --exclude "scripts" --exclude "media/*.mp3" $"($root)/" "front-primary:/var/www/html/trident.pink/"
  print "✓ deployed → https://trident.pink/"
}
