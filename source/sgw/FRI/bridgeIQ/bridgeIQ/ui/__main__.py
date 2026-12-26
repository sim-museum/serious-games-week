# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys
from PyQt6.QtWidgets import QApplication
from .main_window import MainWindow
from .styles import apply_global_style


def main():
    app = QApplication(sys.argv)
    app.setApplicationName("BridgeIQ")
    app.setStyle("Fusion")

    apply_global_style(app)

    window = MainWindow()
    window.show()
    sys.exit(app.exec())


if __name__ == "__main__":
    main()
