// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::i18n::{self, LANGUAGES};
use go_ui::C_LANG;
use slint::{ComponentHandle, LogicalSize, Model};

#[test]
fn all_languages_load_and_switch() {
    hermetic_home();
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = go_ui::build();
    {
        let mut a = st.borrow_mut();
        a.engine_allowed = false;
        a.cfg.path = None;
    }
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    let english = i18n::tr("timer settings");
    let english_pass = go_ui::mt("pass-button-text", "Pass");
    let (mut differing, mut menu_differing) = (0, 0);
    for (i, (code, name)) in LANGUAGES.iter().enumerate() {
        win.invoke_menu_activated((C_LANG + i) as i32);
        assert_eq!(i18n::lang(), *code, "{name}");
        assert_eq!(st.borrow().cfg.s("general/lang", ""), *code);
        let t = i18n::tr("timer settings");
        assert!(!t.is_empty());
        if *code != "en" && t != english {
            differing += 1;
        }
        go_ui::refresh(&win, &st);
        let pass = win.global::<go_ui::Tr>().get_pass();
        assert_eq!(pass.as_str(), go_ui::mt("pass-button-text", "Pass"), "{name}: the Pass button");
        let tr = win.global::<go_ui::Tr>();
        assert_eq!(tr.get_ok().as_str(), go_ui::mt("OK", "OK"), "{name}: the dialog OK");
        assert_eq!(tr.get_cancel().as_str(), go_ui::mt("Cancel", "Cancel"), "{name}: the dialog Cancel");
        assert_eq!(tr.get_tab_winrate().as_str(), go_ui::mt("tab:winrate", "Win Rate"), "{name}: graph tab");
        assert_eq!(tr.get_tab_advice().as_str(), go_ui::mt("tab:advice", "Advice"), "{name}: info tab");
        assert_eq!(tr.get_stat_loss().as_str(), go_ui::mt("stats:pointslost", "Points Lost"), "{name}: stats row");
        if *code == "fr" {
            assert_eq!(tr.get_tab_winrate().as_str(), "Pronostic");
            assert_eq!(tr.get_tab_advice().as_str(), "Conseils");
            assert_eq!(tr.get_pass().as_str(), "Passer");
        }
        let menu: Vec<_> = (0..win.get_menu().row_count()).map(|i| win.get_menu().row_data(i).unwrap()).collect();
        let eq = menu.iter().find(|e| e.id == go_ui::C_EQUALIZE as i32).expect("equalize entry");
        assert_eq!(eq.text.as_str(), go_ui::mt("analysis:equalize", "Equalize visits"), "{name}: menu");
        assert!(!eq.text.is_empty());
        if *code != "en" && pass.as_str() != english_pass {
            menu_differing += 1;
        }
        st.borrow_mut().open_form(go_ui::forms::FormId::Clock);
        go_ui::refresh(&win, &st);
        assert_eq!(win.get_form_title().as_str(), t);
        st.borrow_mut().close_form();
    }
    assert!(differing >= 8, "most of the ten other catalogues translate this message: {differing}");
    assert!(menu_differing >= 8, "the Pass button is translated in most catalogues: {menu_differing}");
    assert_eq!(go_ui::mt("no such message id", "fallback text"), "fallback text", "an id without a catalogue entry shows the English text");
    assert_eq!(i18n::tr("no such message id"), "no such message id");
    assert!(!i18n::set_lang("xx"));
    i18n::set_lang("en");
    assert_eq!(i18n::tr("timer settings"), english);
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
