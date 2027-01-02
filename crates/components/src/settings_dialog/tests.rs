//! RFC-083 §15 items 1, 2, 4, 5, 8, level 2: the Settings dialog says what it does, in both languages, asks
//! before it forgets, and tells the shell what was chosen. Mounted as the shell mounts it; clicks and keys
//! are sent to the elements, and what the dialog sent out is read back.

use std::cell::RefCell;

use dioxus::dioxus_core::ElementId;
use dioxus::prelude::*;
use keyboard_types::{Code, Modifiers};
use omriss_ui::i18n::Locale;
use omriss_ui::{Colors, LineSpacing, Palette, TextSize, WritingFont};

use super::{
    Disclosure, LanguageChoice, SettingsDialog, SettingsDone, SettingsEvent, SettingsView,
};
use crate::test_keys::{click, press, send_composing, settle};
use crate::test_texts::{Rendered, elements_in};

thread_local! {
    static SHOWN: RefCell<Option<(Locale, SettingsView)>> = const { RefCell::new(None) };
    static SENT: RefCell<Vec<SettingsEvent>> = const { RefCell::new(Vec::new()) };
    static CLOSED: RefCell<u32> = const { RefCell::new(0) };
}

fn view() -> SettingsView {
    SettingsView {
        language: LanguageChoice::Computer,
        text_size: omriss_ui::TextSize::NORMAL,
        colors: omriss_ui::Colors::Computer,
        writing_font: omriss_ui::WritingFont::Mono,
        line_spacing: omriss_ui::LineSpacing::Normal,
        system_palette: omriss_ui::Palette::Dark,
        detected: Locale::En,
        wrap: true,
        remember: true,
        recent_count: 3,
        open: Vec::new(),
        done: None,
    }
}

fn host() -> Element {
    let (locale, first) = SHOWN.with(|s| s.borrow().clone()).expect("a view");
    let locale = use_signal(move || locale);
    let mut shown = use_signal(move || first);
    rsx! {
        SettingsDialog {
            locale,
            view: shown(),
            // The shell owns what is open; the test stands in for it.
            on_event: move |event| {
                SENT.with(|s| s.borrow_mut().push(event));
                if let SettingsEvent::Disclosure(d, open) = event {
                    let mut now = shown();
                    now.open.retain(|o| *o != d);
                    if open {
                        now.open.push(d);
                    }
                    shown.set(now);
                }
            },
            on_close: move |()| CLOSED.with(|c| *c.borrow_mut() += 1),
        }
    }
}

fn mounted(locale: Locale, view: SettingsView) -> VirtualDom {
    SHOWN.with(|s| *s.borrow_mut() = Some((locale, view)));
    SENT.with(|s| s.borrow_mut().clear());
    CLOSED.with(|c| *c.borrow_mut() = 0);
    let mut dom = VirtualDom::new(host);
    dom.rebuild_in_place();
    settle(&mut dom);
    dom
}

fn sent() -> Vec<SettingsEvent> {
    SENT.with(|s| s.borrow().clone())
}

fn closed() -> u32 {
    CLOSED.with(|c| *c.borrow())
}

fn button<'a>(all: &'a [Rendered], text: &str) -> &'a Rendered {
    all.iter()
        .find(|e| e.tag == "button" && e.text.contains(text))
        .unwrap_or_else(|| panic!("no button says {text:?}: {:?}", buttons(all)))
}

fn buttons(all: &[Rendered]) -> Vec<&str> {
    all.iter()
        .filter(|e| e.tag == "button")
        .map(|e| e.text.as_str())
        .collect()
}

fn id_of(e: &Rendered) -> ElementId {
    e.id.expect("a listener")
}

fn click_on(dom: &mut VirtualDom, text: &str) {
    let all = elements_in(dom);
    click(dom, id_of(button(&all, text)));
}

fn open_both() -> SettingsView {
    SettingsView {
        open: vec![Disclosure::LineWrapping, Disclosure::RecentFiles],
        ..view()
    }
}

fn all_text(dom: &VirtualDom) -> String {
    elements_in(dom)
        .iter()
        .map(|e| e.text.clone())
        .collect::<Vec<_>>()
        .join(" | ")
}

fn size_radios(dom: &VirtualDom) -> Vec<Rendered> {
    elements_in(dom)
        .into_iter()
        .filter(|e| e.attr("type") == Some("radio") && e.attr("name") == Some("settings-text-size"))
        .collect()
}

/// RFC-080 §11.2: the text size is always visible, one choice for each size offered, each written at its
/// own size whatever the page is at now.
#[test]
fn the_text_size_is_always_visible_each_size_written_at_its_own_size() {
    for locale in Locale::ALL {
        for current in TextSize::OFFERED {
            let dom = mounted(
                *locale,
                SettingsView {
                    text_size: current,
                    ..view()
                },
            );
            let radios = size_radios(&dom);
            assert_eq!(
                radios.len(),
                TextSize::OFFERED.len(),
                "a choice for each size offered"
            );
            for (radio, size) in radios.iter().zip(TextSize::OFFERED) {
                assert_eq!(
                    radio.attr("value"),
                    Some(size.percent().to_string().as_str())
                );
                assert_eq!(
                    radio.attr("checked") == Some("true"),
                    size == current,
                    "only the size it is at is chosen"
                );
            }
            // Each sample is `size / current` of what is around it, so that it is `size` on the screen.
            let samples: Vec<_> = elements_in(&dom)
                .into_iter()
                .filter(|e| e.attr("class") == Some("settings-size-sample"))
                .collect();
            assert_eq!(samples.len(), TextSize::OFFERED.len());
            for (sample, size) in samples.iter().zip(TextSize::OFFERED) {
                let want = format!(
                    "font-size: {:.4}em",
                    f64::from(size.percent()) / f64::from(current.percent())
                );
                assert!(
                    sample.attr("style").is_some_and(|s| s.contains(&want)),
                    "{:?} should say {want}",
                    sample.attr("style")
                );
            }
            let text = all_text(&dom);
            for size in TextSize::OFFERED {
                let words = format!("({}%)", size.percent());
                let words_ja = format!("({}%)", size.percent());
                assert!(
                    text.contains(&words) || text.contains(&words_ja),
                    "{} names {}%: {text}",
                    locale.tag(),
                    size.percent()
                );
            }
        }
    }
}

#[test]
fn the_sizes_are_named_in_the_language() {
    let en = all_text(&mounted(Locale::En, view()));
    // Each step is larger than the one before, and the words say so (RFC-080 section 15.15): none is "extra" or "very" of another's word.
    for name in [
        "Normal (100%)",
        "Large (125%)",
        "Larger (150%)",
        "Even larger (175%)",
        "Largest (200%)",
    ] {
        assert!(en.contains(name), "{en}");
    }
    let ja = all_text(&mounted(Locale::Ja, view()));
    for name in [
        "標準(100%)",
        "大きい(125%)",
        "より大きい(150%)",
        "さらに大きい(175%)",
        "最大(200%)",
    ] {
        assert!(ja.contains(name), "{ja}");
    }
}

#[test]
fn choosing_another_size_says_so_and_clicking_the_chosen_one_says_nothing() {
    let mut dom = mounted(Locale::En, view());
    let radios = size_radios(&dom);
    click(&mut dom, id_of(&radios[0]));
    assert_eq!(sent(), []);
    click(&mut dom, id_of(&radios[2]));
    assert_eq!(sent(), [SettingsEvent::TextSize(TextSize::OFFERED[2])]);
}

#[test]
fn a_size_other_than_normal_is_something_reset_would_change_and_says_so() {
    assert!(view().reset_would_change().is_empty());
    let large = SettingsView {
        text_size: TextSize::OFFERED[1],
        ..view()
    };
    assert_eq!(large.reset_would_change(), ["settings.reset.text_size"]);
    let mut dom = mounted(Locale::En, large);
    click_on(&mut dom, "Reset to defaults");
    assert!(
        all_text(&dom).contains("Text size: normal"),
        "{}",
        all_text(&dom)
    );
}

#[test]
fn language_is_always_visible_each_in_its_own_words_and_the_computers_says_which_it_is_now() {
    for locale in Locale::ALL {
        let dom = mounted(*locale, view());
        let all = elements_in(&dom);
        let radios: Vec<_> = all
            .iter()
            .filter(|e| {
                e.attr("type") == Some("radio") && e.attr("name") == Some("settings-language")
            })
            .collect();
        assert_eq!(
            radios.len(),
            Locale::ALL.len() + 1,
            "a choice for each, and the computer's"
        );
        let text = all_text(&dom);
        for entry in Locale::ALL {
            assert!(text.contains(entry.native_name()), "{text}");
        }
        assert!(
            text.contains(Locale::En.native_name()) && text.contains("English"),
            "the computer's language is named: {text}"
        );
        assert_eq!(
            radios
                .iter()
                .filter(|r| r.attr("checked") == Some("true"))
                .count(),
            1,
            "one is chosen"
        );
    }
}

#[test]
fn choosing_a_language_says_so_and_clicking_the_chosen_one_says_nothing() {
    let mut dom = mounted(Locale::En, view());
    let all = elements_in(&dom);
    let ja = all
        .iter()
        .find(|e| e.attr("value") == Some(Locale::Ja.tag()))
        .expect("Japanese");
    click(&mut dom, id_of(ja));
    assert_eq!(
        sent(),
        vec![SettingsEvent::Language(LanguageChoice::Chosen(Locale::Ja))]
    );
    // A chosen language clicked again is not a change either.
    let mut dom = mounted(
        Locale::En,
        SettingsView {
            language: LanguageChoice::Chosen(Locale::Ja),
            ..view()
        },
    );
    let all = elements_in(&dom);
    let ja = all
        .iter()
        .find(|e| e.attr("value") == Some(Locale::Ja.tag()))
        .unwrap();
    click(&mut dom, id_of(ja));
    assert!(sent().is_empty(), "{:?}", sent());
    // "The same as my computer" is the chosen one already: a click on it is not a change.
    let mut dom = mounted(Locale::En, view());
    let all = elements_in(&dom);
    let computer = all
        .iter()
        .find(|e| e.attr("value") == Some("computer"))
        .expect("the computer's");
    click(&mut dom, id_of(computer));
    assert!(sent().is_empty(), "{:?}", sent());
}

#[test]
fn the_disclosures_are_closed_labelled_and_a_click_opens_one_and_it_stays_open() {
    for (locale, wrap, recent) in [
        (Locale::En, "Line wrapping", "Recent files"),
        (Locale::Ja, "行の折り返し", "最近使ったファイル"),
    ] {
        let mut dom = mounted(locale, view());
        let all = elements_in(&dom);
        for name in [wrap, recent] {
            let b = button(&all, name);
            assert_eq!(b.attr("aria-expanded"), Some("false"), "{name}");
            assert!(b.attr("aria-controls").is_some(), "{name}");
            assert!(!b.text.contains("Advanced"), "never Advanced: {}", b.text);
        }
        assert!(
            !all_text(&dom).contains(match locale {
                Locale::En => "Wrap long lines",
                Locale::Ja => "長い行を折り返す",
            }),
            "what is inside a closed disclosure is not shown"
        );
        click_on(&mut dom, wrap);
        assert_eq!(
            sent(),
            vec![SettingsEvent::Disclosure(Disclosure::LineWrapping, true)]
        );
        let all = elements_in(&dom);
        assert_eq!(button(&all, wrap).attr("aria-expanded"), Some("true"));
        assert!(
            all.iter().any(|e| e.attr("role") == Some("switch")),
            "its switch is shown"
        );
        click_on(&mut dom, wrap);
        assert_eq!(
            sent().last(),
            Some(&SettingsEvent::Disclosure(Disclosure::LineWrapping, false))
        );
    }
}

#[test]
fn a_disclosure_says_how_many_inside_differ_from_the_default() {
    for (locale, changed) in [(Locale::En, "1 changed"), (Locale::Ja, "1 件変更")] {
        let none = mounted(locale, view());
        assert!(
            !all_text(&none).contains(changed),
            "nothing differs, nothing is said"
        );
        let dom = mounted(
            locale,
            SettingsView {
                wrap: false,
                remember: false,
                ..view()
            },
        );
        let all = elements_in(&dom);
        let wrap = all
            .iter()
            .find(|e| e.attr("aria-controls") == Some("settings-panel-line_wrapping"))
            .unwrap();
        let recent = all
            .iter()
            .find(|e| e.attr("aria-controls") == Some("settings-panel-recent_files"))
            .unwrap();
        for b in [wrap, recent] {
            assert!(b.text.contains(changed), "{}: {changed}", b.text);
        }
        // And the words a screen reader says are whole ones, not a bare number.
        let said: Vec<_> = all
            .iter()
            .filter(|e| e.attr("class") == Some("settings-changed"))
            .map(|e| e.attr("aria-label").unwrap_or_default().to_string())
            .collect();
        assert_eq!(said.len(), 2, "{said:?}");
        assert!(said.iter().all(|s| s.len() > 3), "{said:?}");
    }
}

#[test]
fn a_switch_says_its_state_in_words_and_in_its_role() {
    for (locale, on_word, off_word) in [(Locale::En, "On", "Off"), (Locale::Ja, "オン", "オフ")]
    {
        let dom = mounted(locale, open_both());
        let all = elements_in(&dom);
        let switches: Vec<_> = all
            .iter()
            .filter(|e| e.attr("role") == Some("switch"))
            .collect();
        assert_eq!(switches.len(), 2);
        for s in &switches {
            assert_eq!(s.attr("aria-checked"), Some("true"));
            assert!(s.text.ends_with(on_word), "{}", s.text);
        }
        let dom = mounted(
            locale,
            SettingsView {
                wrap: false,
                remember: false,
                ..open_both()
            },
        );
        for s in elements_in(&dom)
            .iter()
            .filter(|e| e.attr("role") == Some("switch"))
        {
            assert_eq!(s.attr("aria-checked"), Some("false"));
            assert!(s.text.ends_with(off_word), "{}", s.text);
        }
    }
}

#[test]
fn wrapping_is_turned_off_and_on_by_its_switch_without_asking() {
    let mut dom = mounted(Locale::En, open_both());
    click_on(&mut dom, "Wrap long lines");
    assert_eq!(sent(), vec![SettingsEvent::Wrap(false)]);
}

#[test]
fn turning_remembering_off_with_files_asks_first_and_says_it_clears_and_how_many() {
    for (locale, number) in [(Locale::En, "3 files"), (Locale::Ja, "3 件")] {
        let mut dom = mounted(locale, open_both());
        let all = elements_in(&dom);
        let switch = all
            .iter()
            .find(|e| e.attr("role") == Some("switch") && e.attr("id") == Some("settings-remember"))
            .unwrap();
        click(&mut dom, id_of(switch));
        assert!(sent().is_empty(), "nothing is done before the answer");
        let text = all_text(&dom);
        assert!(text.contains(number), "{text}");
        let question: Vec<_> = elements_in(&dom)
            .into_iter()
            .filter(|e| e.attr("class") == Some("settings-question"))
            .collect();
        assert_eq!(question.len(), 1, "{text}");
        // The safe answer is the one that has the focus.
        let all = elements_in(&dom);
        let safe = all
            .iter()
            .find(|e| e.tag == "button" && e.attr("autofocus") == Some("true"))
            .expect("a safe answer has the focus");
        assert!(
            safe.text.contains(match locale {
                Locale::En => "Keep remembering",
                Locale::Ja => "記憶を続ける",
            }),
            "{}",
            safe.text
        );
        click(&mut dom, id_of(safe));
        assert!(sent().is_empty(), "the safe answer changes nothing");
        // Ask again and say yes.
        let switch = switch_id(&dom);
        click(&mut dom, switch);
        let all = elements_in(&dom);
        let yes = all
            .iter()
            .find(|e| {
                e.tag == "button"
                    && e.text.contains(match locale {
                        Locale::En => "Turn off and clear the list",
                        Locale::Ja => "オフにして一覧を消去する",
                    })
            })
            .unwrap();
        click(&mut dom, id_of(yes));
        assert_eq!(sent(), vec![SettingsEvent::RememberOff]);
    }
}

fn switch_id(dom: &VirtualDom) -> ElementId {
    let all = elements_in(dom);
    let found = all
        .iter()
        .find(|e| e.attr("id") == Some("settings-remember"))
        .expect("the switch");
    id_of(found)
}

#[test]
fn with_no_files_there_is_nothing_to_forget_so_it_is_not_asked_and_turning_on_is_not_asked() {
    let mut dom = mounted(
        Locale::En,
        SettingsView {
            recent_count: 0,
            ..open_both()
        },
    );
    let switch = switch_id(&dom);
    click(&mut dom, switch);
    assert_eq!(sent(), vec![SettingsEvent::RememberOff]);
    let mut dom = mounted(
        Locale::En,
        SettingsView {
            remember: false,
            recent_count: 0,
            ..open_both()
        },
    );
    let switch = switch_id(&dom);
    click(&mut dom, switch);
    assert_eq!(sent(), vec![SettingsEvent::RememberOn]);
}

#[test]
fn clearing_the_list_names_the_count_asks_once_and_is_off_when_there_is_nothing_to_clear() {
    let mut dom = mounted(Locale::En, open_both());
    click_on(&mut dom, "Clear the list");
    assert!(sent().is_empty());
    assert!(all_text(&dom).contains("3 files"), "{}", all_text(&dom));
    // The "yes" is the same words as the button it replaced; the question has its own two.
    click_on(&mut dom, "Clear the list");
    assert_eq!(sent(), vec![SettingsEvent::ClearRecent]);

    let dom = mounted(
        Locale::En,
        SettingsView {
            recent_count: 0,
            ..open_both()
        },
    );
    let all = elements_in(&dom);
    assert_eq!(
        button(&all, "Clear the list").attr("disabled"),
        Some("true"),
        "nothing to clear"
    );
    assert!(all_text(&dom).contains("The list is empty."));
}

#[test]
fn one_file_is_said_in_the_singular() {
    let mut dom = mounted(
        Locale::En,
        SettingsView {
            recent_count: 1,
            ..open_both()
        },
    );
    click_on(&mut dom, "Clear the list");
    let text = all_text(&dom);
    assert!(
        text.contains("1 file") && !text.contains("1 files"),
        "{text}"
    );
}

#[test]
fn reset_names_what_it_will_change_says_the_list_is_kept_and_asks_once() {
    for (locale, reset, yes, kept) in [
        (
            Locale::En,
            "Reset to defaults",
            "Reset these settings",
            "recent",
        ),
        (Locale::Ja, "初期設定に戻す", "これらの設定を戻す", "最近"),
    ] {
        let mut dom = mounted(
            locale,
            SettingsView {
                language: LanguageChoice::Chosen(Locale::Ja),
                wrap: false,
                ..view()
            },
        );
        click_on(&mut dom, reset);
        assert!(sent().is_empty());
        let text = all_text(&dom);
        let items: Vec<_> = elements_in(&dom)
            .into_iter()
            .filter(|e| e.tag == "li")
            .collect();
        assert_eq!(
            items.len(),
            2,
            "the language and the wrapping, and nothing else: {text}"
        );
        assert!(text.contains(kept), "the list is said to be kept: {text}");
        click_on(&mut dom, yes);
        assert_eq!(sent(), vec![SettingsEvent::Reset]);
    }
}

#[test]
fn reset_is_off_when_nothing_differs_and_says_why() {
    for (locale, nothing) in [
        (Locale::En, "Every setting here is at its default."),
        (Locale::Ja, "ここにある設定は、すべて初期設定のままです。"),
    ] {
        let dom = mounted(locale, view());
        let all = elements_in(&dom);
        let reset = all
            .iter()
            .find(|e| e.attr("id") == Some("settings-reset"))
            .unwrap();
        assert_eq!(reset.attr("disabled"), Some("true"));
        assert_eq!(
            reset.attr("aria-describedby"),
            Some("settings-reset-nothing")
        );
        assert!(all_text(&dom).contains(nothing), "{}", all_text(&dom));
    }
}

#[test]
fn what_was_done_is_told_with_its_undo_and_undo_says_so() {
    for done in [
        SettingsDone::Cleared,
        SettingsDone::TurnedOff,
        SettingsDone::Reset,
    ] {
        let mut dom = mounted(
            Locale::En,
            SettingsView {
                done: Some(done),
                ..view()
            },
        );
        let all = elements_in(&dom);
        let status = all
            .iter()
            .find(|e| e.attr("role") == Some("status"))
            .expect("told");
        assert!(status.text.len() > "Undo".len(), "{}", status.text);
        click_on(&mut dom, "Undo");
        assert_eq!(sent(), vec![SettingsEvent::Undo]);
    }
    let dom = mounted(Locale::En, view());
    assert!(
        elements_in(&dom)
            .iter()
            .all(|e| e.attr("role") != Some("status")),
        "nothing done, nothing to undo"
    );
}

#[test]
fn escape_closes_a_question_first_and_the_dialog_the_next_time_but_not_while_composing() {
    let mut dom = mounted(Locale::En, open_both());
    let root = {
        let all = elements_in(&dom);
        id_of(
            all.iter()
                .find(|e| e.attr("role") == Some("dialog"))
                .unwrap(),
        )
    };
    click_on(&mut dom, "Clear the list");
    assert!(
        elements_in(&dom)
            .iter()
            .any(|e| e.attr("class") == Some("settings-question"))
    );
    // An input method's own Esc ends its composition and nothing else.
    send_composing(&mut dom, root, Code::Escape, Modifiers::empty());
    assert_eq!(closed(), 0);
    assert!(
        elements_in(&dom)
            .iter()
            .any(|e| e.attr("class") == Some("settings-question"))
    );
    press(&mut dom, root, Code::Escape);
    assert_eq!(closed(), 0, "the question went, the dialog stayed");
    assert!(
        elements_in(&dom)
            .iter()
            .all(|e| e.attr("class") != Some("settings-question"))
    );
    press(&mut dom, root, Code::Escape);
    assert_eq!(closed(), 1);
    assert!(sent().is_empty(), "closing is not a choice");
}

#[test]
fn the_close_button_closes() {
    let mut dom = mounted(Locale::En, view());
    click_on(&mut dom, "Close");
    assert_eq!(closed(), 1);
}

fn colors_radios(dom: &VirtualDom) -> Vec<Rendered> {
    elements_in(dom)
        .into_iter()
        .filter(|e| e.attr("type") == Some("radio") && e.attr("name") == Some("settings-colors"))
        .collect()
}

/// RFC-080 §11.2: Colors are always visible, one choice for each, each as a sample in its own palette.
#[test]
fn the_colors_are_always_visible_each_choice_a_sample_in_its_own_palette() {
    for locale in Locale::ALL {
        let dom = mounted(*locale, view());
        let radios = colors_radios(&dom);
        assert_eq!(radios.len(), Colors::ALL.len(), "five choices");
        for (radio, choice) in radios.iter().zip(Colors::ALL) {
            assert_eq!(radio.attr("value"), Some(choice.attr()));
            assert_eq!(
                radio.attr("checked") == Some("true"),
                choice == Colors::Computer
            );
        }
        let swatches: Vec<_> = elements_in(&dom)
            .into_iter()
            .filter(|e| e.attr("class") == Some("settings-swatch"))
            .collect();
        assert_eq!(swatches.len(), Colors::ALL.len());
        for (swatch, choice) in swatches.iter().zip(Colors::ALL) {
            assert_eq!(swatch.attr("data-colors"), Some(choice.attr()));
        }
    }
}

#[test]
fn the_computers_choice_says_which_palette_it_is_now_in_the_language() {
    for (palette, en, ja) in [
        (
            Palette::Dark,
            "Same as my computer (currently: Dark)",
            "コンピューターの設定に合わせる(現在: ダーク)",
        ),
        (
            Palette::Light,
            "Same as my computer (currently: Light)",
            "コンピューターの設定に合わせる(現在: ライト)",
        ),
        (
            Palette::DarkHigh,
            "Same as my computer (currently: Dark, high contrast)",
            "コンピューターの設定に合わせる(現在: ダーク(ハイコントラスト))",
        ),
        (
            Palette::LightHigh,
            "Same as my computer (currently: Light, high contrast)",
            "コンピューターの設定に合わせる(現在: ライト(ハイコントラスト))",
        ),
    ] {
        let v = SettingsView {
            system_palette: palette,
            ..view()
        };
        assert!(
            all_text(&mounted(Locale::En, v.clone())).contains(en),
            "{en}"
        );
        assert!(all_text(&mounted(Locale::Ja, v)).contains(ja), "{ja}");
    }
    let named = all_text(&mounted(Locale::En, view()));
    for name in [
        "Light",
        "Dark",
        "Light, high contrast",
        "Dark, high contrast",
    ] {
        assert!(named.contains(name), "{named}");
    }
}

#[test]
fn choosing_other_colors_says_so_and_clicking_the_chosen_ones_says_nothing() {
    let v = SettingsView {
        colors: Colors::Chosen(Palette::Dark),
        ..view()
    };
    let mut dom = mounted(Locale::En, v);
    let radios = colors_radios(&dom);
    click(&mut dom, id_of(&radios[2]));
    assert_eq!(sent(), []);
    click(&mut dom, id_of(&radios[4]));
    assert_eq!(
        sent(),
        [SettingsEvent::Colors(Colors::Chosen(Palette::DarkHigh))]
    );
}

#[test]
fn chosen_colors_are_something_reset_would_change_and_says_so() {
    let v = SettingsView {
        colors: Colors::Chosen(Palette::Light),
        ..view()
    };
    assert_eq!(v.reset_would_change(), ["settings.reset.colors"]);
    let mut dom = mounted(Locale::En, v);
    click_on(&mut dom, "Reset to defaults");
    assert!(
        all_text(&dom).contains("Colors: the same as my computer"),
        "{}",
        all_text(&dom)
    );
}

fn named_radios(dom: &VirtualDom, name: &str) -> Vec<Rendered> {
    elements_in(dom)
        .into_iter()
        .filter(|e| e.attr("type") == Some("radio") && e.attr("name") == Some(name))
        .collect()
}

fn open_display() -> SettingsView {
    SettingsView {
        open: vec![Disclosure::Display],
        ..view()
    }
}

/// RFC-080 §5.1: the font and the line spacing are not always visible; they are in the Display disclosure.
#[test]
fn the_font_and_the_spacing_are_in_the_display_disclosure_and_not_before() {
    for locale in Locale::ALL {
        let closed = mounted(*locale, view());
        assert!(named_radios(&closed, "settings-font").is_empty());
        assert!(named_radios(&closed, "settings-spacing").is_empty());
        let open = mounted(*locale, open_display());
        let fonts = named_radios(&open, "settings-font");
        let spacings = named_radios(&open, "settings-spacing");
        assert_eq!(fonts.len(), WritingFont::ALL.len());
        assert_eq!(spacings.len(), LineSpacing::ALL.len());
        for (radio, font) in fonts.iter().zip(WritingFont::ALL) {
            assert_eq!(radio.attr("value"), Some(font.attr()));
            assert_eq!(
                radio.attr("checked") == Some("true"),
                font == WritingFont::Mono
            );
        }
        for (radio, spacing) in spacings.iter().zip(LineSpacing::ALL) {
            assert_eq!(radio.attr("value"), Some(spacing.attr()));
            assert_eq!(
                radio.attr("checked") == Some("true"),
                spacing == LineSpacing::Normal
            );
        }
    }
}

#[test]
fn each_font_is_written_in_itself_and_each_spacing_is_shown_at_itself() {
    let dom = mounted(Locale::En, open_display());
    let fonts: Vec<_> = elements_in(&dom)
        .into_iter()
        .filter(|e| e.attr("class") == Some("settings-font-sample"))
        .collect();
    assert_eq!(fonts.len(), 3);
    for (sample, font) in fonts.iter().zip(WritingFont::ALL) {
        assert_eq!(sample.attr("data-writing-font"), Some(font.attr()));
    }
    let spacings: Vec<_> = elements_in(&dom)
        .into_iter()
        .filter(|e| e.attr("class") == Some("settings-spacing-sample"))
        .collect();
    assert_eq!(spacings.len(), 3);
    for (sample, spacing) in spacings.iter().zip(LineSpacing::ALL) {
        assert_eq!(sample.attr("data-line-spacing"), Some(spacing.attr()));
        assert_eq!(
            sample.attr("data-writing-font"),
            Some("mono"),
            "the sample is in the font now chosen"
        );
    }
    let text = all_text(&dom);
    for word in [
        "Sans-serif",
        "Serif",
        "Monospace",
        "Normal",
        "Relaxed",
        "Loose",
    ] {
        assert!(text.contains(word), "{word}");
    }
    let ja = all_text(&mounted(Locale::Ja, open_display()));
    for word in ["ゴシック体", "明朝体", "等幅", "標準", "ゆったり", "広い"] {
        assert!(ja.contains(word), "{word}");
    }
}

#[test]
fn choosing_a_font_or_a_spacing_says_so_and_the_chosen_one_says_nothing() {
    let v = SettingsView {
        writing_font: WritingFont::Serif,
        ..open_display()
    };
    let mut dom = mounted(Locale::En, v);
    let fonts = named_radios(&dom, "settings-font");
    click(&mut dom, id_of(&fonts[1]));
    assert_eq!(sent(), []);
    click(&mut dom, id_of(&fonts[0]));
    assert_eq!(sent(), [SettingsEvent::WritingFont(WritingFont::Sans)]);
    let spacings = named_radios(&dom, "settings-spacing");
    click(&mut dom, id_of(&spacings[2]));
    assert_eq!(
        sent().last().copied(),
        Some(SettingsEvent::LineSpacing(LineSpacing::Loose))
    );
}

#[test]
fn a_changed_display_is_said_on_its_disclosure_and_reset_names_both() {
    assert_eq!(view().changed_in(Disclosure::Display), 0);
    let v = SettingsView {
        writing_font: WritingFont::Sans,
        line_spacing: LineSpacing::Loose,
        ..view()
    };
    assert_eq!(v.changed_in(Disclosure::Display), 2);
    assert_eq!(
        v.reset_would_change(),
        ["settings.reset.writing_font", "settings.reset.line_spacing"]
    );
    let one = SettingsView {
        line_spacing: LineSpacing::Relaxed,
        ..view()
    };
    assert_eq!(one.changed_in(Disclosure::Display), 1);
    let text = all_text(&mounted(Locale::En, v));
    assert!(text.contains("2 changed"), "{text}");
}

// ── a language's own name is in its own language (RFC-092 §12.2) ─────────────

/// Every name in its own language in `html`: `(lang, name)`, in order.
fn names_in_their_languages(html: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let open = "<span class=\"language-name\" lang=\"";
    let mut rest = html;
    while let Some(at) = rest.find(open) {
        let after = &rest[at + open.len()..];
        let tag_end = after.find('"').expect("the tag ends");
        let body = &after[tag_end + 2..];
        let end = body.find("</span>").expect("it closes");
        out.push((after[..tag_end].to_string(), body[..end].to_string()));
        rest = &body[end..];
    }
    out
}

/// The markup of the choice labels of the language group, one string for each `<label …>…</label>`.
fn language_labels(html: &str) -> Vec<String> {
    let group = html.find("settings-language").expect("the language group");
    let from = html[..group].rfind("<fieldset").expect("its fieldset");
    let to = from + html[from..].find("</fieldset>").expect("it closes");
    let mut out = Vec::new();
    let mut rest = &html[from..to];
    while let Some(at) = rest.find("<label") {
        let end = at + rest[at..].find("</label>").expect("a label closes");
        out.push(rest[at..end].to_string());
        rest = &rest[end..];
    }
    out
}

#[test]
fn a_languages_name_is_an_element_of_its_own_in_its_own_language_wherever_it_is_shown() {
    for (interface, detected, words) in [
        (Locale::En, Locale::Ja, "Same as my computer (currently: "),
        (Locale::Ja, Locale::En, ""),
    ] {
        let mut shown = view();
        shown.detected = detected;
        let dom = mounted(interface, shown);
        let html = dioxus_ssr::render(&dom);
        let labels = language_labels(&html);
        assert_eq!(labels.len(), Locale::ALL.len() + 1, "{labels:?}");
        // The choices: each language, named in itself, in an element with its own tag; the label has none of its own.
        for (label, entry) in labels.iter().zip(Locale::ALL) {
            let names = names_in_their_languages(label);
            assert_eq!(
                names,
                vec![(entry.tag().to_string(), entry.native_name().to_string())],
                "{interface:?}: {label}"
            );
            let opening = &label[..label.find('>').unwrap()];
            assert!(
                !opening.contains("lang="),
                "the label says no language of its own: {opening}"
            );
        }
        // "Same as my computer (currently: …)": the sentence is the interface's, the name is the detected language's own.
        let computer = labels.last().unwrap();
        assert_eq!(
            names_in_their_languages(computer),
            vec![(
                detected.tag().to_string(),
                detected.native_name().to_string()
            )],
            "{interface:?}: {computer}"
        );
        let opening = &computer[..computer.find('>').unwrap()];
        assert!(!opening.contains("lang="), "{opening}");
        let mut around = computer.clone();
        while let Some(at) = around.find("<span class=\"language-name\"") {
            let end = at + around[at..].find("</span>").unwrap() + "</span>".len();
            around.replace_range(at..end, "");
        }
        assert!(
            !around.contains("lang="),
            "the words around the name are the interface's: {around}"
        );
        assert!(
            around.contains(words) && !around.contains(detected.native_name()),
            "{interface:?}: {around}"
        );
    }
}
