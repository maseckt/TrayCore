# Maintainer: maseckt
# Local build: use the working tree, including uncommitted Rust modules.
pkgname=traycore
pkgver=0.1.0
pkgrel=1
pkgdesc='Linux StatusNotifierItem host for built-in Rust plugins'
arch=('x86_64' 'aarch64')
url='https://github.com/maseckt/TrayCore'
license=('GPL-3.0-only' 'Unlicense')
depends=('glibc' 'libgcc')
makedepends=('cargo')
options=('!debug' '!lto')

# Never let makepkg -C or -c remove the checkout's Rust src/ directory.
BUILDDIR="$startdir/target/makepkg"

build() {
    cd "$startdir"
    cargo build --release --locked --target-dir "$srcdir/target"
}

check() {
    cd "$startdir"
    cargo test --release --locked --target-dir "$srcdir/target"
}

package() {
    cd "$startdir"
    install -Dm755 "$srcdir/target/release/traycore" "$pkgdir/usr/bin/traycore"
    install -Dm644 traycore.service "$pkgdir/usr/lib/systemd/user/traycore.service"
    install -Dm644 README.md "$pkgdir/usr/share/doc/traycore/README.md"
    install -Dm644 vendor/ksni/UNLICENSE "$pkgdir/usr/share/licenses/traycore/ksni-UNLICENSE"
}
