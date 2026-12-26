#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import sys
import os

os.environ['TF_CPP_MIN_LOG_LEVEL'] = '2'
os.environ['TF_ENABLE_ONEDNN_OPTS'] = '0'

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from PyQt6.QtWidgets import QApplication, QSplashScreen, QMessageBox
from PyQt6.QtGui import QPixmap, QFont
from PyQt6.QtCore import Qt, QTimer

from logging_config import setup_logging, get_logger

def exception_hook(exc_type, exc_value, exc_tb):
    import traceback
    logger = get_logger()
    logger.critical("Uncaught exception:", exc_info=(exc_type, exc_value, exc_tb))
    error_msg = ''.join(traceback.format_exception(exc_type, exc_value, exc_tb))
    QMessageBox.critical(None, "Unexpected Error",
                        f"An unexpected error occurred:\n\n{exc_value}\n\n"
                        "See the log file for details.")

def run_check_only() -> int:
    from backend import build_check
    problems, notes = build_check.run_all()
    for n in notes:
        print(f"note: {n}")
    for p in problems:
        print(f"PROBLEM: {p}")
    print("build OK" if not problems else f"{len(problems)} problem(s)")
    return 1 if problems else 0


def main():
    from logging_config import get_default_log_path
    logger = setup_logging(log_file=get_default_log_path(), console=False)
    logger.info("Starting BridgeIQ application")

    sys.excepthook = exception_hook

    app = QApplication.instance() or QApplication(sys.argv)
    app.setApplicationName("BridgeIQ")
    app.setOrganizationName("Bridge")
    app.setApplicationVersion("1.0.0")

    app.setStyle("Fusion")

    from ui import suit_text
    suit_text.install(app)
    from ui import display_names
    display_names.install(app)
    from ui import numpad_zoom
    numpad_zoom.install(app, function_keys=True)

    _SINGLE_KEY = "bridgeIQ-single-instance"
    single_server = None
    from ui.together import isolate_child
    sgw_role = isolate_child()
    try:
        if sgw_role is not None:
            raise RuntimeError("a second player's copy (sgwplay): no single-instance guard")
        from PyQt6.QtNetwork import QLocalServer, QLocalSocket
        single_server = QLocalServer()
        single_server.setSocketOptions(QLocalServer.SocketOption.UserAccessOption)
        if not single_server.listen(_SINGLE_KEY):
            _probe = QLocalSocket()
            _probe.connectToServer(_SINGLE_KEY)
            if _probe.waitForConnected(300):
                _probe.write(b"activate"); _probe.flush()
                _probe.waitForBytesWritten(300); _probe.disconnectFromServer()
                logger.info("bridgeIQ already running — raising the existing window.")
                os._exit(0)
            _probe.abort()
            QLocalServer.removeServer(_SINGLE_KEY)
            single_server.listen(_SINGLE_KEY)
            logger.info("cleared a stale single-instance socket; starting normally.")
    except Exception as e:
        logger.warning(f"single-instance guard unavailable: {e}")

    app.setStyleSheet("""
        QMenu {
            background-color: #f0f0f0;
            color: #000000;
            border: 1px solid #606060;
            padding: 4px;
        }
        QMenu::item {
            background-color: #f0f0f0;
            padding: 6px 30px 6px 20px;
            color: #000000;
        }
        QMenu::item:selected {
            background-color: #3070b0;
            color: #ffffff;
        }
        QMenu::item:disabled {
            color: #808080;
        }
        QMenu::separator {
            height: 1px;
            background-color: #a0a0a0;
            margin: 4px 10px;
        }
        QDialog {
            background-color: #f0f0f0;
            color: #000000;
        }
        QDialog QGroupBox {
            background-color: #f8f8f8;
            border: 1px solid #c0c0c0;
            border-radius: 4px;
            margin-top: 8px;
            padding-top: 8px;
            color: #000000;
        }
        QDialog QGroupBox::title {
            color: #000000;
        }
        QDialog QLabel {
            color: #000000;
        }
        QDialog QComboBox {
            background-color: #ffffff;
            color: #000000;
            border: 1px solid #a0a0a0;
            padding: 4px;
        }
        QDialog QComboBox QAbstractItemView {
            background-color: #ffffff;
            color: #000000;
            selection-background-color: #3070b0;
            selection-color: #ffffff;
        }
        QDialog QListWidget {
            background-color: #ffffff;
            color: #000000;
            border: 1px solid #a0a0a0;
        }
        QDialog QTextEdit {
            background-color: #ffffff;
            color: #000000;
            border: 1px solid #a0a0a0;
        }
        QDialog QCheckBox {
            color: #000000;
            spacing: 8px;
        }
        /* A visible box: the default indicator is blank on these dialogs,
           so users couldn't see there was anything to click. */
        QDialog QCheckBox::indicator {
            width: 16px;
            height: 16px;
            border: 2px solid #505050;
            border-radius: 3px;
            background-color: #ffffff;
        }
        QDialog QCheckBox::indicator:hover {
            border-color: #3070b0;
        }
        QDialog QCheckBox::indicator:checked {
            background-color: #3070b0;
            border-color: #3070b0;
            image: url(@CHECK@);
        }
        QDialog QCheckBox::indicator:disabled {
            border-color: #b0b0b0;
            background-color: #eeeeee;
        }
        QDialog QPushButton {
            background-color: #e0e0e0;
            color: #000000;
            border: 1px solid #a0a0a0;
            padding: 6px 12px;
            border-radius: 3px;
        }
        QDialog QPushButton:hover {
            background-color: #d0d0d0;
        }
        QDialog QPushButton:pressed {
            background-color: #c0c0c0;
        }
        QDialog QTabWidget::pane {
            background-color: #f0f0f0;
            border: 1px solid #c0c0c0;
        }
        QDialog QTabBar::tab {
            background-color: #e0e0e0;
            color: #000000;
            padding: 6px 12px;
            border: 1px solid #c0c0c0;
            border-bottom: none;
        }
        QDialog QTabBar::tab:selected {
            background-color: #f0f0f0;
        }
        QDialog QScrollArea {
            background-color: #f0f0f0;
            border: 1px solid #c0c0c0;
        }
        QComboBox QAbstractItemView {
            background-color: #f0f0f0;
            color: #000000;
            selection-background-color: #3070b0;
            selection-color: #ffffff;
        }
    """.replace("@CHECK@", os.path.join(
        os.path.dirname(os.path.abspath(__file__)),
        "ui", "assets", "icons", "check.svg").replace(os.sep, "/")))

    splash_pix = QPixmap(400, 250)
    splash_pix.fill(Qt.GlobalColor.white)

    splash = QSplashScreen(splash_pix)
    splash.setFont(QFont("Arial", 14))
    splash.showMessage(
        "bridgeIQ\n\nLoading…",
        Qt.AlignmentFlag.AlignCenter | Qt.AlignmentFlag.AlignBottom,
        Qt.GlobalColor.darkBlue
    )
    splash.show()
    app.processEvents()

    splash.showMessage("bridgeIQ\n\nChecking the build…",
                       Qt.AlignmentFlag.AlignCenter | Qt.AlignmentFlag.AlignBottom,
                       Qt.GlobalColor.darkBlue)
    app.processEvents()
    try:
        from backend import build_check
        problems, notes = build_check.run_all()
    except Exception as e:
        problems, notes = [f"the build check itself failed: {e!r}"], []
    for n in notes:
        logger.info(f"build check: {n}")
    if problems:
        for p in problems:
            logger.critical(f"build check: {p}")
        splash.close()
        QMessageBox.critical(
            None, "bridgeIQ can't start: build problem",
            "bridgeIQ found a problem with this installation and won't play "
            "until it's fixed (it would bid and play wrongly):\n\n• "
            + "\n• ".join(problems)
            + "\n\nUpdate or reinstall bridgeIQ (git pull, or a fresh copy), "
            "then start it again. Details are in the log file.")
        os._exit(1)

    try:
        logger.info("Loading bridgeIQ...")
        from ui.main_window import MainWindow

        window = MainWindow()
        logger.info("Main window created successfully")

        def _bring_to_front():
            try:
                window.showNormal()
                window.setWindowState(
                    (window.windowState() & ~Qt.WindowState.WindowMinimized)
                    | Qt.WindowState.WindowActive)
                window.raise_(); window.activateWindow()
            except Exception:
                pass
        if single_server is not None:
            def _on_second_launch():
                conn = single_server.nextPendingConnection()
                if conn is not None:
                    conn.disconnectFromServer()
                _bring_to_front()
            single_server.newConnection.connect(_on_second_launch)

        def _active_screen():
            return app.primaryScreen()

        def _show_on_active_screen():
            try:
                scr_obj = _active_screen()
                scr = scr_obj.availableGeometry()
                logger.info(
                    f"placement: active screen '{scr_obj.name()}' avail={scr}; "
                    f"all screens={[(s.name(), s.geometry()) for s in app.screens()]}")
                window.setGeometry(scr)
            except Exception as _e:
                logger.warning(f"placement geometry failed: {_e}")
            window.showMaximized()
            try:
                window.setWindowState(
                    (window.windowState() & ~Qt.WindowState.WindowMinimized)
                    | Qt.WindowState.WindowMaximized | Qt.WindowState.WindowActive)
            except Exception:
                pass
            window.raise_()
            window.activateWindow()
            try:
                logger.info(
                    f"window after show: geom={window.geometry()} "
                    f"frame={window.frameGeometry()} visible={window.isVisible()} "
                    f"state={int(window.windowState())}")
            except Exception:
                pass

        def show_main():
            splash.finish(window)
            if sgw_role is not None:
                from ui.together import start_child
                start_child(window, sgw_role)
                logger.info("Application ready (a second player's copy)")
                return
            _show_on_active_screen()
            QTimer.singleShot(400, _show_on_active_screen)
            from ui.together import plan_on_start
            plan_on_start(window)
            logger.info("Application ready")

        QTimer.singleShot(1000, show_main)

        exit_code = app.exec()
        logger.info(f"Application exiting with code {exit_code}")
        os._exit(exit_code)

    except Exception as e:
        logger.exception("Failed to start application")
        splash.close()
        QMessageBox.critical(None, "Startup Error",
                            f"Failed to start BridgeIQ:\n\n{e}\n\n"
                            "See the log file for details.")
        sys.exit(1)


def run_text_mode() -> int:
    from logging_config import get_default_log_path
    setup_logging(log_file=get_default_log_path(), console=False)
    from backend import build_check
    problems, _notes = build_check.run_all()
    if problems:
        print("biq can't start: the build check found problems.")
        for p in problems:
            print(f"PROBLEM: {p}")
        return 1
    import text_mode
    return text_mode.main(sys.argv[1:])


if __name__ == "__main__":
    if "--check" in sys.argv[1:]:
        sys.exit(run_check_only())
    if "--textmode" in sys.argv[1:]:
        sys.exit(run_text_mode())
    if (sys.platform.startswith("linux") and not os.environ.get("DISPLAY")
            and not os.environ.get("WAYLAND_DISPLAY")
            and not os.environ.get("QT_QPA_PLATFORM")):
        print("No graphical display found: starting in text mode.")
        sys.exit(run_text_mode())
    main()
