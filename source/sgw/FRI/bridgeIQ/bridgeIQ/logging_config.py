# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import logging
import os
import sys
from datetime import datetime
from typing import Optional


def setup_logging(
    log_level: int = logging.INFO,
    log_file: Optional[str] = None,
    console: bool = True
) -> logging.Logger:
    logger = logging.getLogger('bridgeIQ')
    logger.setLevel(log_level)
    logger.propagate = False

    logger.handlers.clear()

    formatter = logging.Formatter(
        '%(asctime)s - %(name)s - %(levelname)s - %(message)s',
        datefmt='%Y-%m-%d %H:%M:%S'
    )

    if console:
        console_handler = logging.StreamHandler(sys.stdout)
        console_handler.setLevel(log_level)
        console_handler.setFormatter(formatter)
        logger.addHandler(console_handler)

    if log_file:
        try:
            log_dir = os.path.dirname(log_file)
            if log_dir and not os.path.exists(log_dir):
                os.makedirs(log_dir)

            file_handler = logging.FileHandler(log_file, encoding='utf-8')
            file_handler.setLevel(log_level)
            file_handler.setFormatter(formatter)
            logger.addHandler(file_handler)
        except Exception as e:
            if console:
                logger.warning(f"Could not create log file: {e}")

    return logger


def get_logger(name: str = 'bridgeIQ') -> logging.Logger:
    return logging.getLogger(name)

def get_default_log_path() -> str:
    data_home = os.environ.get('XDG_DATA_HOME', os.path.expanduser('~/.local/share'))
    log_dir = os.path.join(data_home, 'bridgeIQ', 'logs')
    timestamp = datetime.now().strftime('%Y%m%d')
    return os.path.join(log_dir, f'bridgeIQ_{timestamp}.log')
