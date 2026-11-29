# Third-party licensing

WallSway's original code is licensed under the [MIT License](../LICENSE). Third-party components retain their own licenses. The source distribution does not bundle compiled Rust binaries, Qt libraries, Python bindings or vendored crates.

## Rust dependencies

The [dependency inventory](third-party-rust.tsv) lists the 241 third-party packages in Cargo.lock, their declared license expressions and upstream references, including dependencies for other platforms. License declarations are metadata, not a substitute for upstream license texts and copyright notices. Binary or vendored distributions are subject to applicable third-party notice and source obligations, including MPL-2.0 for option-ext.

## Desktop dependencies

WallSway uses PySide6 and Qt 6 through system-installed packages. LGPLv3 terms are available for applicable modules; actual terms depend on the installed packages. D-Bus Python and PyGObject have separate licenses. Redistribution is subject to the applicable license terms, including notices, source availability and library replacement rights where required.

- [Qt for Python licensing](https://doc.qt.io/qtforpython-6/licenses.html)
- [Qt LGPL obligations](https://www.qt.io/development/open-source-lgpl-obligations)
- [GNU LGPL v3](https://www.gnu.org/licenses/lgpl-3.0.html)

## Third-party notices

WallSway uses PySide6 and Qt 6 (QtCore, QtGui and QtWidgets) under the applicable LGPL option. Copies of the [LGPL v3](licenses/LGPL-3.0.txt) and [GPL v3](licenses/GPL-3.0.txt) are provided for reference. Qt and PySide6 are obtained separately through the system package manager. Their upstream copyright notices and license files remain with those packages. WallSway does not restrict replacement of compatible system libraries or reverse engineering for debugging modifications to those libraries.

Upstream source references: [Qt](https://code.qt.io/), [PySide6](https://code.qt.io/cgit/pyside/pyside-setup.git/), [Fedora Qt packages](https://packages.fedoraproject.org/pkgs/qt6-qtbase/), and [Fedora PySide6 packages](https://packages.fedoraproject.org/pkgs/python-pyside6/). These references identify upstream projects; they are not a written offer of corresponding source for a bundled binary distribution.

## Artwork and wallpapers

No font files or downloaded wallpapers are bundled. Wallpapers retain their respective rights. WallSway is not affiliated with Wallhaven or KDE.
