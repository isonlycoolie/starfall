use starfall_answer::*;

fn styled(text: &str) -> Vec<String> {
    parts(text).into_iter().map(|p| p.styled).collect()
}

#[test]
fn bold_words_carry_no_stars_to_the_person() {
    let text = "**NO TRADE, CAPITAL PRESERVED.** I checked *both* pairs.\n\n- **EURUSD is 1.0608.** It fell.\n- **GBPUSD** rests.";
    let all = parts(text);
    assert_eq!(all.len(), 3);
    assert_eq!(all[0].plain, "NO TRADE, CAPITAL PRESERVED. I checked both pairs.");
    assert_eq!(all[0].styled, "**NO TRADE\\, CAPITAL PRESERVED\\.** I checked *both* pairs\\.");
    assert_eq!((all[1].mark.as_str(), all[1].depth), ("•", 0));
    assert_eq!(
        plain(text),
        "NO TRADE, CAPITAL PRESERVED. I checked both pairs.\n\n• EURUSD is 1.0608. It fell.\n• GBPUSD rests."
    );
}
#[test]
fn stars_that_open_nothing_are_not_shown() {
    assert_eq!(plain("The price is **1.06"), "The price is 1.06");
    assert_eq!(plain("**Score:**6 of 10"), "Score:6 of 10");
    assert_eq!(plain("2 * 3 = 6 and file_name_one"), "2 * 3 = 6 and file_name_one");
}
#[test]
fn lists_keep_their_numbers_and_what_is_inside_of_them() {
    let all = parts("Do this:\n3. Open it\n4. Save it\n   - as a copy\n\n   And close it.");
    let of: Vec<_> = all.iter().map(|p| (p.mark.as_str(), p.depth, p.plain.as_str())).collect();
    let steps = [("3.", 0, "Open it"), ("4.", 0, "Save it"), ("•", 1, "as a copy"), ("", 0, "And close it.")];
    // Only a list that begins with 1 may follow a line at once.
    assert_eq!(of[0], ("", 0, "Do this:\n3. Open it\n4. Save it"));
    let all = parts("3. Open it\n4. Save it\n   - as a copy\n\n   And close it.");
    let of: Vec<_> = all.iter().map(|p| (p.mark.as_str(), p.depth, p.plain.as_str())).collect();
    assert_eq!(of, steps);
    assert_eq!(parts("• One\n• Two").len(), 2);
}
#[test]
fn titles_tables_and_code_are_words_too() {
    let table = "## Prices\n\n| Pair | Price | Score |\n|---|---|---|\n| EURUSD | 1.0608 | 6 |\n| GBPUSD | 1.27 | |";
    assert_eq!(plain(table), "Prices\n• EURUSD: Price 1.0608, Score 6\n• GBPUSD: Price 1.27, Score");
    assert_eq!(styled("## Prices")[0], "**Prices**");
    let code = &parts("```sh\nls *.txt\n```")[0];
    assert_eq!((code.kind, code.styled.as_str()), (Kind::Code, "ls *.txt"));
    assert_eq!(styled("press `a*b`")[0], "press `a*b`");
}
#[test]
fn only_pages_can_be_opened() {
    assert_eq!(styled("[site](https://a.b/c)")[0], "[site](<https://a.b/c>)");
    assert_eq!(styled("[run](file:///c:/x.exe)")[0], "run");
    assert_eq!(plain("a <b>c</b> & d"), "a <b>c</b> & d");
}
#[test]
fn long_dashes_become_commas() {
    assert_eq!(tidy("No trade — it fell"), "No trade, it fell");
    assert_eq!(tidy("No trade—it fell -- twice"), "No trade, it fell, twice");
    assert_eq!(tidy("**NO TRADE.** — wait"), "**NO TRADE.** wait");
    assert_eq!(tidy("9–17, 2024 – 2025"), "9-17, 2024-2025");
    assert_eq!(tidy("— first\n— second"), "- first\n- second");
    assert_eq!(tidy("`a — b`, git --help, a-b"), "`a — b`, git --help, a-b");
    assert_eq!(tidy("```\na — b\n```\n---"), "```\na — b\n```\n---");
    assert_eq!(tidy("Done —"), "Done");
}
#[test]
fn whatever_comes_is_shown_somehow() {
    for text in [
        "",
        "   ",
        "***",
        "****",
        "- ",
        "[",
        "`",
        "|",
        "> quoted",
        "# ",
        "\\",
        "日本語 **太字**です",
        "<",
        "1.0608",
        "\u{e541}",
    ] {
        let _ = (parts(text), plain(text), tidy(text));
    }
    assert_eq!(plain("> quoted"), "quoted");
    assert_eq!(plain("1.0608 is the price"), "1.0608 is the price");
    assert_eq!(plain("日本語 **太字**です"), "日本語 太字です");
}
