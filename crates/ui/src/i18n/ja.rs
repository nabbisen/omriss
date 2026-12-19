//! Japanese catalog (RFC-043).
//!
//! Entries MUST stay sorted by key and unique, and every key MUST also exist
//! in the English catalog; `i18n_tests` enforces all three.
pub(super) static CATALOG: &[(&str, &str)] = &[
    ("aria.breadcrumb", "セクションパス"),
    ("aria.document_map", "ドキュメントマップ"),
    ("aria.editor", "セクションテキストを編集"),
    ("aria.outline", "ドキュメントのアウトライン"),
    ("aria.status_bar", "ステータスバー"),
    ("aria.toolbar", "ツールバー"),
    ("breadcrumb.collapsed", "省略されたセクション"),
    ("breadcrumb.root", "ドキュメント"),
    (
        "capability.disabled.experimental_format",
        "このフォーマットはまだテスト中です。",
    ),
    (
        "capability.disabled.external_change_conflict",
        "ディスク上のファイルが変更されました。編集前に再読み込みしてください。",
    ),
    (
        "capability.disabled.level_limit",
        "この見出し、またはその下の見出しは、その向きにはこれ以上動かせません。見出しのレベルは1から6までです。",
    ),
    (
        "capability.disabled.list_or_quote",
        "この見出し、またはその下の見出しはリストか引用の中にあるため、omriss ではこの変更ができません。変えたいときは、プレーンファイルテキストで直してください。",
    ),
    ("capability.disabled.no_parent", "すでに最上位レベルです。"),
    (
        "capability.disabled.no_sibling",
        "交換できる項目がありません。",
    ),
    (
        "capability.disabled.read_only_format",
        "このファイルは表示のみで、まだ編集できません。",
    ),
    (
        "capability.disabled.reads_differently",
        "この変更をすると、omriss がドキュメントの一部を違う形で読み取ることになるため、行えません。",
    ),
    ("capability.disabled.root_node", "これはトップレベルです。"),
    (
        "capability.disabled.setext_two_levels",
        "=== や --- で下線を引いた見出しには、2つのレベルしかありません。これ以上変えると見出しが「#」形式に書き換わるため、書いたままにしています。変えたいときは、プレーンファイルテキストで直してください。",
    ),
    (
        "capability.disabled.unsafe_preservation",
        "この編集はファイルの他の部分を変更する可能性があります。",
    ),
    (
        "capability.disabled.unsupported_for_format",
        "このアクションはこのファイル形式では使用できません。",
    ),
    ("dialog.close", "閉じる"),
    (
        "dialog.confirm_delete.body",
        "このセクションとすべての子セクションを削除しますか？元に戻す操作で取り消せます。",
    ),
    ("dialog.confirm_delete.cancel", "キャンセル"),
    ("dialog.confirm_delete.confirm", "削除"),
    ("dialog.confirm_delete.title", "セクションを削除？"),
    (
        "dialog.discard.body",
        "保存されていない変更を破棄しますか？",
    ),
    ("dialog.discard.cancel", "キャンセル"),
    ("dialog.discard.confirm", "破棄"),
    ("dialog.discard.title", "未保存の変更"),
    (
        "dialog.ext_modified.body",
        "omrissが最後にこのファイルを読み込むか保存した後で、別のプログラムがファイルを変更（または削除）しました。「上書き」はファイルを現在の文書で置き換えます。「ディスクから再読み込み」は文書をファイルの現在の内容で置き換えます。Ctrl+Z で未保存のテキストを元に戻せます。",
    ),
    ("dialog.ext_modified.cancel", "キャンセル"),
    ("dialog.ext_modified.overwrite", "上書き"),
    ("dialog.ext_modified.reload", "ディスクから再読み込み"),
    ("dialog.ext_modified.save_as", "名前を付けて保存…"),
    ("dialog.ext_modified.title", "ディスク上のファイル変更"),
    ("dialog.filter.all_supported", "すべての対応形式"),
    (
        "dialog.open_recent.empty",
        "最近使ったファイルはありません。",
    ),
    ("dialog.open_recent.list", "最近使ったファイル"),
    (
        "dialog.open_recent.off",
        "最近使ったファイルは記憶されていません。設定の「最近使ったファイル」でオンにできます。",
    ),
    ("dialog.open_recent.settings", "設定を開く"),
    ("dialog.open_recent.title", "最近使ったファイルを開く"),
    ("dialog.section_title.add.confirm", "追加"),
    (
        "dialog.section_title.add_after.title",
        "後ろにセクションを追加",
    ),
    (
        "dialog.section_title.add_inside.title",
        "内側にセクションを追加",
    ),
    (
        "dialog.section_title.add_top_level.title",
        "最上位セクションを追加",
    ),
    ("dialog.section_title.cancel", "キャンセル"),
    ("dialog.section_title.placeholder", "セクションタイトル…"),
    ("dialog.section_title.rename.confirm", "名前を変更"),
    ("dialog.section_title.rename.title", "セクション名を変更"),
    (
        "dialog.settings.intro",
        "ここで選んだ内容は、すぐに使われて保存されます。",
    ),
    ("dialog.split.cancel", "キャンセル"),
    ("dialog.split.confirm", "追加"),
    ("dialog.split.placeholder", "新しいセクションのタイトル…"),
    ("dialog.split.title", "子セクションを追加"),
    ("dialog.unsaved.body", "未保存の変更があります。"),
    ("dialog.unsaved.cancel", "キャンセル"),
    ("dialog.unsaved.discard", "保存せずに閉じる"),
    ("dialog.unsaved.save", "保存"),
    ("dialog.unsaved.title", "未保存の変更"),
    ("document_map.action.add_after", "後ろにセクションを追加"),
    ("document_map.action.add_after_short", "後ろ"),
    ("document_map.action.add_inside", "内側にセクションを追加"),
    ("document_map.action.add_inside_short", "内側"),
    (
        "document_map.action.add_top_level",
        "最上位セクションを追加",
    ),
    ("document_map.action.delete", "削除"),
    (
        "document_map.action.join_with_previous",
        "前のセクション内容に統合",
    ),
    (
        "document_map.action.join_with_previous.title",
        "このセクションの見出し記号を削除し、見出しテキストと本文を前のセクション内容に残します",
    ),
    ("document_map.action.move_down", "下へ移動"),
    (
        "document_map.action.move_inside_previous",
        "前のセクションの内側へ移動",
    ),
    ("document_map.action.move_out_one_level", "一段階外側へ移動"),
    ("document_map.action.move_up", "上へ移動"),
    ("document_map.action.rename", "名前を変更"),
    (
        "document_map.action.show_plain_text",
        "プレーンファイルテキストを表示",
    ),
    ("document_map.actions", "セクションアクション"),
    ("document_map.add_top_level", "最上位"),
    ("document_map.create_actions", "セクションを追加"),
    (
        "document_map.empty",
        "セクションはまだありません — 文書全体がひとつの層です。",
    ),
    ("document_map.hide_short", "隠す"),
    (
        "document_map.no_headings_hint",
        "# で見出しを追加して整理を始めましょう。",
    ),
    (
        "document_map.no_members",
        "このJSONには、表示できるキーや項目がありません。",
    ),
    (
        "document_map.plain_text",
        "このファイルには表示できる構造がありません。テキストは「プレーンファイルテキスト」で表示・編集できます。",
    ),
    (
        "document_map.plain_text_view_only",
        "このファイルには表示できる構造がありません。テキストは「プレーンファイルテキスト」で表示できますが、大きすぎるため編集はできません。",
    ),
    ("document_map.strip", "マップ"),
    ("document_map.title", "ドキュメントマップ"),
    (
        "document_map.too_large_editable",
        "このファイルには {limit} を超える項目があり、構造として表示するには多すぎます。テキストは「プレーンファイルテキスト」で表示・編集できます。",
    ),
    (
        "document_map.too_large_view_only",
        "このファイルには {limit} を超える項目があり、構造として表示するには多すぎます。テキストは「プレーンファイルテキスト」で表示できますが、大きすぎるため編集はできません。",
    ),
    (
        "document_map.unreadable",
        "このファイルを{format}として読み取れなかったため、構造を表示できません。テキストは「プレーンファイルテキスト」で表示・編集できます。有効な{format}になると、構造が表示されます。",
    ),
    (
        "document_map.unreadable_view_only",
        "このファイルを{format}として読み取れなかったため、構造を表示できません。テキストは「プレーンファイルテキスト」で表示できますが、大きすぎるため編集はできません。有効な{format}になると、構造が表示されます。",
    ),
    (
        "document_map.unsupported_format",
        "omrissはまだ{format}ファイルの構造を表示できません。テキストは「プレーンファイルテキスト」で表示・編集できます。",
    ),
    (
        "document_map.unsupported_format_view_only",
        "omrissはまだ{format}ファイルの構造を表示できません。テキストは「プレーンファイルテキスト」で表示できますが、大きすぎるため編集はできません。",
    ),
    ("editor.body.placeholder", "このセクションの本文を入力…"),
    ("editor.preview", "プレビュー"),
    ("editor.source", "ソース"),
    (
        "error.dialog.did_not_open.open",
        "ファイルの選択画面を開けなかったため、ファイルは開かれていません。",
    ),
    (
        "error.dialog.did_not_open.open_linux",
        "ファイルの選択画面を開けなかったため、ファイルは開かれていません。選択画面を表示するには、お使いのデスクトップのファイル選択ポータルか zenity が必要です。ファイルのパスを omriss に渡して開くこともできます。",
    ),
    (
        "error.dialog.did_not_open.save",
        "ファイルの選択画面を開けなかったため、何も保存されていません。入力した内容はこのまま残っています。",
    ),
    (
        "error.dialog.did_not_open.save_linux",
        "ファイルの選択画面を開けなかったため、何も保存されていません。入力した内容はこのまま残っています。選択画面を表示するには、お使いのデスクトップのファイル選択ポータルか zenity が必要です。ファイルのパスを omriss に渡して開くこともできます。",
    ),
    (
        "error.input_not_received",
        "直前の入力が omriss に届かず、何も保存されていません。入力欄のテキストをコピーしてください（Ctrl+A、Ctrl+C）。",
    ),
    (
        "error.open.command_line_option",
        "omrissにはファイルのパスを渡せますが、オプションは使えません。ファイルのパスを付けるか、何も付けずに起動してください。",
    ),
    (
        "error.open.internal",
        "omrissはこのファイルを編集用に準備できませんでした。ファイルは変更されていません。この問題を報告してください。ファイルは手元に残しておいてください。",
    ),
    (
        "error.open.io.general",
        "omrissはこのファイルを読み取れませんでした。ほかのプログラムで開けるか確認してから、もう一度お試しください。",
    ),
    (
        "error.open.io.is_a_directory",
        "これはフォルダーで、ファイルではありません。開くファイルを選んでください。",
    ),
    (
        "error.open.io.permission_denied",
        "omrissにはこのファイルを読み取る権限がありません。ファイルの権限を確認するか、別のファイルを選んでください。",
    ),
    (
        "error.open.not_found",
        "{path} にファイルがありません。移動または名前の変更が行われた可能性があります。「開く」から選び直してください。",
    ),
    (
        "error.open.not_utf8",
        "このファイルはUTF-8のテキストではないため、omrissでは安全に開けません。作成したプログラムでUTF-8のテキストファイルとして保存し直してから、もう一度開いてください。",
    ),
    (
        "error.open.too_large",
        "このファイルは {limit} を超えており、omrissが安全に開ける上限を超えています。ファイルは変更されていません。大きなファイルに対応したプログラムで開いてください。",
    ),
    ("error.open_failed", "このファイルを開けませんでした。"),
    (
        "error.save.folder_missing",
        "このファイルがあったフォルダーはもうありません。内容は失われていません。別名で保存してください。",
    ),
    (
        "error.save.permission_denied",
        "ここに保存する権限がありません。内容は失われていません。別名で保存してください。",
    ),
    (
        "error.save.read_only",
        "この場所は読み取り専用です。内容は失われていません。別名で保存してください。",
    ),
    (
        "error.save.storage_full",
        "ディスクの空きがありません。内容は失われていません。空き容量を確保するか、別名で保存してください。",
    ),
    (
        "error.save_failed",
        "ここには保存できませんでした。内容は失われていません。別名で保存してください。",
    ),
    (
        "error.stale_edit",
        "ドキュメントが変更されたため、編集は適用されませんでした。",
    ),
    (
        "error.struct.cannot_move_into_descendant",
        "セクションを自身の子セクションに移動することはできません。",
    ),
    (
        "error.struct.inside_block",
        "追加しませんでした。この位置の見出しは、コードブロック、コメント、HTMLブロックの中になります。",
    ),
    (
        "error.struct.invalid_level",
        "これ以上深い階層には移動できません。",
    ),
    (
        "error.struct.level_limit",
        "この見出し、またはその下の見出しは、その向きにはこれ以上動かせません。見出しのレベルは1から6までです。",
    ),
    (
        "error.struct.no_sibling",
        "結合できる隣のセクションがありません。",
    ),
    (
        "error.struct.not_done",
        "変更しませんでした。ドキュメントはそのままです。",
    ),
    (
        "error.struct.reads_differently",
        "この変更をすると、omriss がドキュメントの一部を違う形で読み取ることになるため、変更しませんでした。ドキュメントはそのままです。",
    ),
    (
        "error.struct.stale_node",
        "セクションが存在しなくなりました。ビューを更新します。",
    ),
    (
        "error.struct.unsupported_style",
        "この見出し、またはその下の見出しはリストか引用の中にあるため、omriss ではこの変更ができません。変えたいときは、プレーンファイルテキストで直してください。",
    ),
    ("focus.children", "サブセクション"),
    (
        "focus.empty_body",
        "このセクションにはまだ本文がありません。",
    ),
    (
        "focused_content.empty_section_hint",
        "ここに書き始めるか、ドキュメントマップを使って小セクションを追加してください。",
    ),
    (
        "focused_content.json.empty_value_hint",
        "値がありません。種類を変更するにはプレーンファイルテキストを使用してください。",
    ),
    (
        "focused_content.json.error.invalid_number",
        "この数値はまだ有効ではありません。",
    ),
    (
        "focused_content.json.error.invalid_raw_value",
        "このテキストは有効なJSONに見えません。",
    ),
    (
        "focused_content.json.error.unsafe_change",
        "この変更は安全に行えませんでした。",
    ),
    (
        "focused_content.json.error.unsupported_change",
        "このJSONの変更はまだサポートされていません。",
    ),
    (
        "focused_content.json.group_hint",
        "ドキュメントマップから項目を選んでください。",
    ),
    ("focused_content.json.item_count_label", "項目数"),
    ("focused_content.json.kind.empty", "空"),
    ("focused_content.json.kind.number", "数値"),
    ("focused_content.json.kind.onoff", "オン/オフ"),
    ("focused_content.json.kind.text", "テキスト"),
    ("focused_content.json.list_member", "項目 {number}"),
    ("focused_content.json.onoff.off", "オフ"),
    ("focused_content.json.onoff.on", "オン"),
    ("focused_content.json.raw_text_label", "生テキスト"),
    (
        "focused_content.json.show_as_text",
        "この部分をテキストとして表示",
    ),
    ("focused_content.title", "ライティングエリア"),
    (
        "keyboard.overview.hint",
        "↑/↓ で選択  ·  Enter でズームイン  ·  Esc で戻る",
    ),
    ("menu.file.new", "新規作成"),
    ("menu.file.open", "開く…"),
    ("menu.file.open_recent", "最近使ったファイルを開く…"),
    ("menu.file.save", "保存"),
    ("menu.file.save_as", "名前を付けて保存…"),
    ("menu.help", "ヘルプ"),
    ("menu.help.about", "Omriss について"),
    ("menu.language", "言語"),
    ("menu.settings", "設定"),
    ("nav.back", "戻る"),
    ("nav.first_child", "最初の子セクション"),
    ("nav.forward", "進む"),
    ("nav.next_sibling", "次へ"),
    ("nav.parent", "親セクション"),
    ("nav.prev_sibling", "前へ"),
    (
        "nav.stale_section",
        "前のセクションは存在しなくなりました。最も近い祖先に移動しました。",
    ),
    ("nav.up", "上の階層へ"),
    (
        "outline.empty",
        "セクションはまだありません — 文書全体がひとつの層です。",
    ),
    (
        "outline.no-headings.hint",
        "# で見出しを追加して整理を始めましょう。",
    ),
    ("outline.title", "アウトライン"),
    ("overview.card.items", "{count}件"),
    ("overview.card.items_one", "1件"),
    ("overview.card.subsections", "小見出し{count}件"),
    ("overview.card.subsections_one", "小見出し1件"),
    ("palette.no_results", "該当するコマンドがありません。"),
    ("palette.placeholder", "アクションを検索…"),
    ("palette.title", "クイックアクション"),
    ("preview.remote.label", "リモート画像は読み込まれていません"),
    ("preview.remote.load", "リモート画像を読み込む"),
    (
        "preview.remote.loaded",
        "この文書では、リモート画像を読み込みました。",
    ),
    (
        "preview.remote.notice",
        "このプレビューには、読み込まれていないリモート画像が{count}枚あります。読み込まないかぎり、このプレビューを開いたことは誰にも伝わりません。",
    ),
    (
        "preview.remote.notice_one",
        "このプレビューには、読み込まれていないリモート画像が1枚あります。読み込まないかぎり、このプレビューを開いたことは誰にも伝わりません。",
    ),
    ("raw.back", "エディタに戻る"),
    ("raw.edit", "編集"),
    (
        "raw.editing_notice",
        "ファイルテキストを編集しています。保存するか、このビューを離れるか、別の場所をクリックすると変更が反映されます。Ctrl+Z で元に戻せます。",
    ),
    ("raw.editor_label", "ファイルテキストを編集"),
    (
        "raw.readonly_notice",
        "読み取り専用です。ファイルテキストを変更するには「編集」を選んでください。",
    ),
    (
        "raw.source_label",
        "プレーンファイルテキスト（読み取り専用）",
    ),
    ("raw.stop_editing", "編集を終える"),
    ("raw.title", "プレーンファイルテキスト"),
    (
        "raw.too_large_to_edit",
        "このテキストは {limit} を超えており、ここで編集するには大きすぎます。読み取り専用で表示しており、ファイルは変更されません。",
    ),
    ("search.close", "閉じる"),
    ("search.kind.heading", "見出し"),
    ("search.kind.key", "キー"),
    ("search.no_results", "結果なし。"),
    ("search.placeholder", "検索…"),
    ("search.results", "結果"),
    ("search.scope.document", "文書全体"),
    ("search.scope.section", "現在のセクション"),
    ("search.title", "検索"),
    ("search.unavailable", "文書を開くと検索できます。"),
    ("settings.changed", "{count} 件変更"),
    (
        "settings.changed.label",
        "初期設定から {count} 件変更されています",
    ),
    (
        "settings.language.computer",
        "コンピューターの設定に合わせる(現在: {language})",
    ),
    ("settings.name.disclosures", "設定画面で開いている部分"),
    ("settings.name.document_map", "ドキュメントマップの表示"),
    ("settings.name.language", "言語"),
    ("settings.name.line_wrap", "行の折り返し"),
    ("settings.name.recent_files", "最近使ったファイルの一覧"),
    (
        "settings.name.remember_recent",
        "最近使ったファイルを記憶するかどうか",
    ),
    (
        "settings.name.some_recent_files",
        "最近使ったファイルの一覧（一部の項目）",
    ),
    ("settings.name.text_size", "文字の大きさ"),
    (
        "settings.name.window_maximized",
        "ウィンドウを最大化するかどうか",
    ),
    ("settings.name.window_size", "ウィンドウの大きさ"),
    (
        "settings.notice.cannot_save",
        "設定を保存できませんでした（{why}）。今の変更は、omriss を閉じるまで有効です。次に設定を変えたとき、もう一度保存を試みます。",
    ),
    ("settings.notice.dismiss", "閉じる"),
    (
        "settings.notice.read_again",
        "設定ファイルをまた読み込めるようになったので、変更した内容を保存しました。ファイルにあるほかの設定はそのまま残してあり、次に omriss を起動したときから使われます。",
    ),
    (
        "settings.notice.repaired",
        "一部の設定を読み込めませんでした（{names}）。それらは使わず、設定ファイルにはそのまま残します。omriss で変更すると書き換わります。ほかの設定は、そのまま使っています。",
    ),
    (
        "settings.notice.unreadable_kept",
        "設定ファイルを読み込めなかったため、初期の設定で動いています。古いファイルは {backup} として残してあります。",
    ),
    (
        "settings.notice.unreadable_left",
        "設定ファイル {file} を読み込めなかったため、ファイルはそのままにして、初期の設定で動いています。変更した内容はすぐに反映され、omriss がファイルを読み込めるようになったときに保存します。",
    ),
    (
        "settings.notice.unreadable_left_later",
        "設定ファイル {file} を読み込めなかったため、ファイルはそのままにしました。変更した内容はすぐに反映され、omriss がファイルを読み込めるようになったときに保存します。",
    ),
    (
        "settings.notice.unreadable_not_moved",
        "設定ファイル {file} を読み込めず、別の場所に移すこともできなかったため、ファイルはそのままにして、初期の設定で動いています。変更した内容はすぐに反映され、omriss がファイルを別の場所に移せるようになったときに保存します。",
    ),
    (
        "settings.notice.unreadable_not_moved_later",
        "設定ファイル {file} を読み込めず、別の場所に移すこともできなかったため、ファイルはそのままにしました。変更した内容はすぐに反映され、omriss がファイルを別の場所に移せるようになったときに保存します。",
    ),
    (
        "settings.notice.unreadable_set_aside",
        "設定ファイルを読み込めなかったため、別の場所に移しました。古いファイルは {backup} として残してあります。",
    ),
    ("settings.off", "オフ"),
    ("settings.on", "オン"),
    ("settings.recent.clear", "一覧を消去する"),
    (
        "settings.recent.clear_ask_many",
        "{count} 件のファイルを忘れます。ファイル自体には何もしません。",
    ),
    (
        "settings.recent.clear_ask_one",
        "1 件のファイルを忘れます。ファイル自体には何もしません。",
    ),
    ("settings.recent.cleared", "一覧を消去しました。"),
    (
        "settings.recent.count_many",
        "一覧には {count} 件のファイルがあります。",
    ),
    (
        "settings.recent.count_one",
        "一覧には 1 件のファイルがあります。",
    ),
    ("settings.recent.empty", "一覧は空です。"),
    (
        "settings.recent.help",
        "一覧は、このコンピューターの設定ファイルに、ファイルの場所として保存されます。オフにしている間、omriss は一覧を書き込みません。",
    ),
    ("settings.recent.keep", "一覧を残す"),
    (
        "settings.recent.off_ask_many",
        "オフにすると一覧も消去されます。{count} 件のファイルを忘れます。ファイル自体には何もしません。",
    ),
    (
        "settings.recent.off_ask_one",
        "オフにすると一覧も消去されます。1 件のファイルを忘れます。ファイル自体には何もしません。",
    ),
    ("settings.recent.off_no", "記憶を続ける"),
    ("settings.recent.off_yes", "オフにして一覧を消去する"),
    ("settings.recent.remember", "最近開いたファイルを記憶する"),
    ("settings.recent.title", "最近使ったファイル"),
    (
        "settings.recent.turned_off",
        "最近使ったファイルを記憶しないようにして、一覧を消去しました。",
    ),
    ("settings.reset", "初期設定に戻す"),
    ("settings.reset.ask", "次の設定が変わります:"),
    ("settings.reset.done", "設定を初期設定に戻しました。"),
    (
        "settings.reset.language",
        "言語: コンピューターの設定に合わせる",
    ),
    ("settings.reset.no", "今の設定を残す"),
    (
        "settings.reset.nothing",
        "ここにある設定は、すべて初期設定のままです。",
    ),
    (
        "settings.reset.recent_kept",
        "最近使ったファイルの一覧は消去されません。",
    ),
    ("settings.reset.remember", "最近使ったファイル: 記憶する"),
    ("settings.reset.text_size", "文字の大きさ: 標準"),
    ("settings.reset.wrap", "行の折り返し: オン"),
    ("settings.reset.yes", "これらの設定を戻す"),
    (
        "settings.text_size.help",
        "文字、ボタン、その間隔をまとめて大きくします。それぞれの大きさは、その大きさで表示されます。",
    ),
    ("settings.text_size.large", "大きい"),
    ("settings.text_size.larger", "とても大きい"),
    ("settings.text_size.normal", "標準"),
    ("settings.text_size.option", "{name}（{percent}%）"),
    ("settings.text_size.title", "文字の大きさ"),
    ("settings.undo", "元に戻す"),
    (
        "settings.why.no_folder",
        "このコンピューターには設定用のフォルダーがありません",
    ),
    (
        "settings.why.not_allowed",
        "omriss が設定フォルダーに書き込む許可がありません",
    ),
    (
        "settings.why.other",
        "コンピューターがファイルを書き込めませんでした",
    ),
    ("settings.why.storage_full", "ディスクの空きがありません"),
    (
        "settings.wrap.help",
        "オン: 長い行は次の行に続きます。オフ: 長い行は 1 行のままで、横にスクロールして読みます。",
    ),
    ("settings.wrap.title", "行の折り返し"),
    ("settings.wrap.wrap", "長い行を折り返す"),
    (
        "stats.message.sections",
        "{words}語 \u{b7} {count}セクション",
    ),
    (
        "stats.message.sections_focused",
        "{focused}語（このセクション） / 全体{words}語 \u{b7} {count}セクション",
    ),
    ("stats.message.values", "{words}語 \u{b7} 値{count}個"),
    (
        "stats.message.values_focused",
        "{focused}語（選択中） / 全体{words}語 \u{b7} 値{count}個",
    ),
    ("stats.sections", "セクション"),
    ("stats.words", "語"),
    (
        "status.action_not_run",
        "同じ瞬間に入力があったため、操作は実行されませんでした。入力した文字は残っています。もう一度操作できます。",
    ),
    ("status.crlf", "CRLF"),
    (
        "status.input_recovered",
        "直前の入力が omriss に届いていませんでしたが、復元しました。もう一度操作してください。",
    ),
    (
        "status.late_keys_at_end",
        "最後に入力した文字は、入力した場所が変わっていたため、このセクションの末尾に追加しました。",
    ),
    (
        "status.late_keys_not_made",
        "入力した場所が変わっていたため、最後に入力した内容は反映していません。もう一度入力してください。",
    ),
    ("status.lf", "LF"),
    ("status.mixed_endings", "混在"),
    (
        "status.no_level_above",
        "ここが一番上です。これより上の階層はありません。",
    ),
    ("status.ready", "準備完了"),
    (
        "status.reloaded",
        "ディスクから再読み込みしました。Ctrl+Z で未保存のテキストを元に戻せます。",
    ),
    ("status.saved", "保存しました"),
    (
        "status.saved_unconfirmed",
        "保存しましたが、ディスクからの確認が得られませんでした。繰り返し起こる場合は、ディスクを確認してください。",
    ),
    (
        "status.structure_change.appeared.one",
        "この変更で文書の構造が変わりました \u{2014} 新しいセクションが 1 個追加されました。",
    ),
    (
        "status.structure_change.appeared.other",
        "この変更で文書の構造が変わりました \u{2014} 新しいセクションが {count} 個追加されました。",
    ),
    (
        "status.structure_change.both",
        "この変更で文書の構造が変わりました。",
    ),
    (
        "status.structure_change.cause",
        "閉じられていない <!--、<?、<script>、<!DOCTYPE、<![CDATA[ がそれより前にあると、このようなことが起こります。",
    ),
    (
        "status.structure_change.disappeared.one",
        "この変更で文書の構造が変わりました \u{2014} 1 個のセクションが見出しではなくなりました。",
    ),
    (
        "status.structure_change.disappeared.other",
        "この変更で文書の構造が変わりました \u{2014} {count} 個のセクションが見出しではなくなりました。",
    ),
    ("status.structure_change.undo", "Ctrl+Z で元に戻せます。"),
    ("status.unsaved", "未保存の変更"),
    (
        "structure_error.internal_invariant_failed",
        "問題が発生しました。ファイルは変更されていません。",
    ),
    (
        "structure_error.invalid_syntax",
        "このファイルは正しい形式ではないようです。",
    ),
    (
        "structure_error.too_large",
        "このファイルはこの方法で表示するには大きすぎます。",
    ),
    (
        "structure_error.unsafe_range",
        "この変更を安全に行うことができませんでした。",
    ),
    (
        "structure_error.unsupported_feature",
        "この部分は表示できますが、安全な編集にはまだ対応していません。",
    ),
    ("toolbar.redo", "やり直し"),
    ("toolbar.undo", "元に戻す"),
    ("view.hide_document_map", "ドキュメントマップを隠す"),
    ("view.show_document_map", "ドキュメントマップを表示"),
    ("view.stats", "統計を表示"),
    (
        "welcome.hint",
        "Markdown ファイルを開くか、新規作成してください。",
    ),
    ("welcome.tagline", "レイヤーで考える。Markdownで書く。"),
];
