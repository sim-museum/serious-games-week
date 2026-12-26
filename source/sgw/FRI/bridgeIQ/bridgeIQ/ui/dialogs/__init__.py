# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from .player_config import PlayerConfigDialog
from .match_control import MatchControlDialog
from .deal_filter import DealFilterDialog
from .score_table import ScoreTableDialog
from .simulation import SimulationDialog
from .refprog_simulation import RefProgSimulationDialog
from .end_of_hand import EndOfHandDialog, PassedOutDialog
from .teams_score import TeamsScoreDialog
from .replay_view import ReplayViewDialog
from .compare_replay import CompareReplayDialog
from .deal_converter import DealConverterDialog
from .evaluate_dialog import EvaluateDialog
from .hand_evaluation_dialog import HandEvaluationDialog
from .auction_tricks_dialog import AuctionTricksDialog
from .claim_dialog import ClaimDialog
from .bid_list_dialog import BidListDialog
from .remark_dialog import RemarkDialog, ViewRemarkDialog
from .review_dialog import ReviewDialog
from .log_viewer_dialog import LogViewerDialog, PreviousLogsDialog
from .lead_signal_dialog import LeadSignalDialog, StrengthDialog, ConfigCheckDialog
from .minibridge_dialog import MiniBridgeDialog, RubberScoringDialog, MultiplayDialog
from .explanation_dialog import ExplanationDialog

__all__ = [
    'PlayerConfigDialog',
    'MatchControlDialog',
    'DealFilterDialog',
    'ScoreTableDialog',
    'SimulationDialog',
    'RefProgSimulationDialog',
    'EndOfHandDialog',
    'PassedOutDialog',
    'TeamsScoreDialog',
    'ReplayViewDialog',
    'CompareReplayDialog',
    'DealConverterDialog',
    'EvaluateDialog',
    'HandEvaluationDialog',
    'AuctionTricksDialog',
    'ClaimDialog',
    'BidListDialog',
    'RemarkDialog',
    'ViewRemarkDialog',
    'ReviewDialog',
    'LogViewerDialog',
    'PreviousLogsDialog',
    'LeadSignalDialog',
    'StrengthDialog',
    'ConfigCheckDialog',
    'MiniBridgeDialog',
    'RubberScoringDialog',
    'MultiplayDialog',
    'ExplanationDialog',
]
