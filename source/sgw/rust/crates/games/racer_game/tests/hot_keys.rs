// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_game::stream::Streamer;
use racer_launcher::dash::Dash;
use std::time::Duration;

#[test]
fn hot_keys_reach_the_dashboard_and_only_with_telemetry_on() {
    unsafe { std::env::remove_var("JM_TELEMETRY") };
    assert!(Streamer::from_env("t", "c").is_none());
    unsafe { std::env::set_var("JM_TELEMETRY", "0") };
    assert!(Streamer::from_env("t", "c").is_none());
    let mut dash = Dash::listen(0).expect("a free loopback port");
    let cport = { let s = std::net::UdpSocket::bind("127.0.0.1:0").unwrap(); s.local_addr().unwrap().port() };
    unsafe { std::env::set_var("JM_TELEMETRY", "1") };
    unsafe { std::env::set_var("JM_TELEMETRY_PORT", dash.port.to_string()) };
    unsafe { std::env::set_var("JM_TELEMETRY_CMD_PORT", cport.to_string()) };
    let mut st = Streamer::from_env("t", "c").expect("telemetry on");
    for k in racer_view::input::HOT_KEYS { st.key(k); }
    std::thread::sleep(Duration::from_millis(100));
    dash.poll();
    assert_eq!(dash.keys, ["shifttab", "ctrltab", "ctrln", "ctrla", "ctrll"], "every key arrived, in order");
    assert!(dash.take_game_keys() && dash.model.keys_rx == 5);
    assert_eq!(st.errors, 0);
}
