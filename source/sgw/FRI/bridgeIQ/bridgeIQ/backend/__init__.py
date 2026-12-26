# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from .engine import BridgeEngine
from .models import (
    BoardState, Player, Contract, Bid, Card, Trick,
    Hand, Suit, Rank, Seat, Vulnerability, PlayerType
)
from .scoring import ScoringTable, ScoringType, BoardResult
from .pavlicek import (
    deal_to_number, number_to_deal,
    format_deal_base72, int_to_base72, base72_to_int,
    format_deal_base62, int_to_base62, base62_to_int,
    pbn_to_deal_number, deal_number_to_pbn
)

from .bdl_reader import BDLReader, BDLDeal, load_bdl_file
from .pbn_exporter import PBNExporter

from .config_io import (
    ConfigIO, BridgePreferences,
    MouseConfig, DisplayConfig, BiddingConfig, LoggingConfig,
    ScoringConfig, MatchConfig, PlayerConfig,
    get_default_preferences, save_default_preferences
)


__all__ = [
    'BridgeEngine',

    'BoardState', 'Player', 'Contract', 'Bid', 'Card', 'Trick',
    'Hand', 'Suit', 'Rank', 'Seat', 'Vulnerability', 'PlayerType',

    'ScoringTable', 'ScoringType', 'BoardResult',

    'deal_to_number', 'number_to_deal',
    'format_deal_base72', 'int_to_base72', 'base72_to_int',
    'format_deal_base62', 'int_to_base62', 'base62_to_int',
    'pbn_to_deal_number', 'deal_number_to_pbn',

    'BDLReader', 'BDLDeal', 'load_bdl_file',
    'PBNExporter',

    'ConfigIO', 'BridgePreferences',
    'MouseConfig', 'DisplayConfig', 'BiddingConfig', 'LoggingConfig',
    'ScoringConfig', 'MatchConfig', 'PlayerConfig',
    'get_default_preferences', 'save_default_preferences',
]


import os as _os
if _os.environ.get("BIQ_RUST") == "1":
    from . import rust_backend as _rust_backend
    _rust_backend.install()
