# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import atexit
import ctypes
import os
import sys
import threading
from ctypes import c_int, c_char, Structure, POINTER
from ctypes.util import find_library
from typing import Tuple, Dict, List

_lib_path = find_library("dds") or "libdds.so.0"
_dds = ctypes.CDLL(_lib_path)

_DDS_LOCK = threading.RLock()

class _DealPBN(Structure):
    _fields_ = [
        ("trump", c_int),
        ("first", c_int),
        ("currentTrickSuit", c_int * 3),
        ("currentTrickRank", c_int * 3),
        ("remainCards", c_char * 80),
    ]


class _FutureTricks(Structure):
    _fields_ = [
        ("nodes", c_int),
        ("cards", c_int),
        ("suit", c_int * 13),
        ("rank", c_int * 13),
        ("equals", c_int * 13),
        ("score", c_int * 13),
    ]


class ddTableDealPBN(Structure):
    _fields_ = [("cards", c_char * 80)]


class ddTableResults(Structure):
    _fields_ = [("resTable", (c_int * 4) * 5)]

_MAXNOOFTABLES = 40


class ddTableDealsPBN(Structure):
    _fields_ = [("noOfTables", c_int),
                ("deals", ddTableDealPBN * (_MAXNOOFTABLES * 5))]


class ddTablesRes(Structure):
    _fields_ = [("noOfBoards", c_int),
                ("results", ddTableResults * (_MAXNOOFTABLES * 5))]


class _parResults(Structure):
    _fields_ = [("parScore", (c_char * 16) * 2),
                ("parContractsString", (c_char * 128) * 2)]


class _allParResults(Structure):
    _fields_ = [("presults", _parResults * _MAXNOOFTABLES)]

_dds.SolveBoardPBN.argtypes = [
    _DealPBN, c_int, c_int, c_int, POINTER(_FutureTricks), c_int
]
_dds.SolveBoardPBN.restype = c_int

_dds.CalcDDtablePBN.argtypes = [ddTableDealPBN, POINTER(ddTableResults)]
_dds.CalcDDtablePBN.restype = c_int

_dds.ErrorMessage.argtypes = [c_int, c_char * 80]
_dds.ErrorMessage.restype = None

_dds.CalcAllTablesPBN.argtypes = [POINTER(ddTableDealsPBN), c_int,
                                  POINTER(c_int), POINTER(ddTablesRes),
                                  POINTER(_allParResults)]
_dds.CalcAllTablesPBN.restype = c_int

_dds.SetMaxThreads.argtypes = [c_int]
_dds.SetMaxThreads.restype = None

_dds.FreeMemory.argtypes = []
_dds.FreeMemory.restype = None

_dds.SetMaxThreads(0)

_exit_code = [0]

_real_exit = sys.exit


def _exit_capture(code=None):
    _exit_code[0] = 0 if code is None else (
        int(code) if isinstance(code, (int, bool)) else 1)
    _real_exit(code)


sys.exit = _exit_capture

_real_excepthook = sys.excepthook


def _excepthook_capture(exc_type, exc, tb):
    if exc_type is not SystemExit:
        _exit_code[0] = 1
    _real_excepthook(exc_type, exc, tb)


sys.excepthook = _excepthook_capture


def _dds_clean_exit():
    if _DDS_LOCK.acquire(timeout=5):
        try:
            _dds.FreeMemory()
        except Exception:
            pass
    try:
        sys.stdout.flush()
        sys.stderr.flush()
    except Exception:
        pass
    os._exit(_exit_code[0])


atexit.register(_dds_clean_exit)

def CalcDDtablePBN(deal: ddTableDealPBN, table_ptr) -> int:
    with _DDS_LOCK:
        return _dds.CalcDDtablePBN(deal, table_ptr)


def get_error_message(code: int) -> str:
    buf = (c_char * 80)()
    _dds.ErrorMessage(c_int(code), buf)
    return buf.value.decode("ascii", errors="replace")

def _c52_to_dds(c52: int):
    return (c52 // 13, 14 - (c52 % 13))


def _dds_to_c52(suit: int, rank: int) -> int:
    return suit * 13 + (14 - rank)

import os as _os
_SOLVE_MODE = int(_os.environ.get("BIQ_DDS_MODE", "1"))


class DDSolver:

    def __init__(self, dds_mode: int = 0):
        self.dds_mode = dds_mode

    def version(self) -> str:
        return "libdds.so.0 (system)"

    def solve(self, strain_i: int, leader: int,
              current_trick_52: List[int],
              sample_pbns: List[str],
              solutions: int = 3) -> Dict[int, List[int]]:
        trump = strain_i - 1

        cur_suit = [0, 0, 0]
        cur_rank = [0, 0, 0]
        for i, c52 in enumerate(current_trick_52[:3]):
            s, r = _c52_to_dds(c52)
            cur_suit[i] = s
            cur_rank[i] = r

        results: Dict[int, List[int]] = {}
        for pbn in sample_pbns:
            dl = _DealPBN()
            dl.trump = trump
            dl.first = leader
            dl.currentTrickSuit = (c_int * 3)(*cur_suit)
            dl.currentTrickRank = (c_int * 3)(*cur_rank)
            dl.remainCards = pbn.encode("utf-8")

            fut = _FutureTricks()
            target = -1
            mode = _SOLVE_MODE
            with _DDS_LOCK:
                rc = _dds.SolveBoardPBN(
                    dl, target, solutions, mode,
                    ctypes.byref(fut), 0
                )
            if rc != 1:
                continue

            for i in range(fut.cards):
                s = fut.suit[i]
                r = fut.rank[i]
                score = fut.score[i]
                c52 = _dds_to_c52(s, r)
                results.setdefault(c52, []).append(score)
                eq = fut.equals[i]
                bit = 2
                while bit <= 14:
                    if eq & (1 << bit):
                        results.setdefault(
                            _dds_to_c52(s, bit), []).append(score)
                    bit += 1

        return results

    def solve_dd_table(self, pbn: str) -> Dict[str, Dict[str, int]]:
        deal = ddTableDealPBN()
        deal.cards = pbn.encode("utf-8")
        table = ddTableResults()
        with _DDS_LOCK:
            rc = _dds.CalcDDtablePBN(deal, ctypes.byref(table))
        if rc != 1:
            raise RuntimeError(
                f"CalcDDtablePBN failed: {get_error_message(rc)}")

        seat_map = ["N", "E", "S", "W"]
        strain_map = ["S", "H", "D", "C", "NT"]
        out: Dict[str, Dict[str, int]] = {s: {} for s in seat_map}
        for st_i, st in enumerate(strain_map):
            for se_i, se in enumerate(seat_map):
                out[se][st] = int(table.resTable[st_i][se_i])
        return out

    def solve_dd_tables_par(self, pbns: List[str], vul_mode: int
                            ) -> List[Tuple[Dict[str, Dict[str, int]], int]]:
        seat_map = ["N", "E", "S", "W"]
        strain_map = ["S", "H", "D", "C", "NT"]
        out = []
        for i in range(0, len(pbns), _MAXNOOFTABLES // 5 or 1):
            chunk = pbns[i:i + (_MAXNOOFTABLES // 5 or 1)]
            deals = ddTableDealsPBN()
            deals.noOfTables = len(chunk)
            for k, pbn in enumerate(chunk):
                deals.deals[k].cards = pbn.encode("utf-8")
            res = ddTablesRes()
            par = _allParResults()
            filt = (c_int * 5)(0, 0, 0, 0, 0)
            with _DDS_LOCK:
                rc = _dds.CalcAllTablesPBN(ctypes.byref(deals), vul_mode, filt,
                                           ctypes.byref(res), ctypes.byref(par))
            if rc != 1:
                raise RuntimeError(
                    f"CalcAllTablesPBN failed: {get_error_message(rc)}")
            for k in range(len(chunk)):
                t = res.results[k]
                tab = {se: {st: int(t.resTable[st_i][se_i])
                            for st_i, st in enumerate(strain_map)}
                       for se_i, se in enumerate(seat_map)}
                txt = par.presults[k].parScore[0].value.decode()
                try:
                    ns_par = int(txt.split()[-1])
                except (ValueError, IndexError):
                    ns_par = 0
                out.append((tab, ns_par))
        return out

    def solve_dd_tables(self, pbns: List[str],
                        strains=("S", "H", "D", "C", "NT")
                        ) -> List[Dict[str, Dict[str, int]]]:
        seat_map = ["N", "E", "S", "W"]
        strain_map = ["S", "H", "D", "C", "NT"]
        want = [1 if st not in strains else 0 for st in strain_map]
        n_strains = sum(1 for w in want if w == 0) or 1
        per_call = max(1, (_MAXNOOFTABLES * 5) // n_strains)
        per_call = min(per_call, _MAXNOOFTABLES)
        out: List[Dict[str, Dict[str, int]]] = []
        for i in range(0, len(pbns), per_call):
            chunk = pbns[i:i + per_call]
            deals = ddTableDealsPBN()
            deals.noOfTables = len(chunk)
            for k, pbn in enumerate(chunk):
                deals.deals[k].cards = pbn.encode("utf-8")
            res = ddTablesRes()
            par = _allParResults()
            filt = (c_int * 5)(*want)
            with _DDS_LOCK:
                rc = _dds.CalcAllTablesPBN(ctypes.byref(deals), -1, filt,
                                           ctypes.byref(res), ctypes.byref(par))
            if rc != 1:
                raise RuntimeError(
                    f"CalcAllTablesPBN failed: {get_error_message(rc)}")
            for k in range(len(chunk)):
                t = res.results[k]
                tab: Dict[str, Dict[str, int]] = {se: {} for se in seat_map}
                for st_i, st in enumerate(strain_map):
                    if want[st_i] == 0:
                        for se_i, se in enumerate(seat_map):
                            tab[se][st] = int(t.resTable[st_i][se_i])
                out.append(tab)
        return out
