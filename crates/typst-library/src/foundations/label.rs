use ecow::{EcoString, eco_format};
use typst_utils::{PicoStr, ResolvedPicoStr};

use crate::diag::StrResult;
use crate::foundations::{Repr, Str, bail, func, scope, ty};

/// 要素に付けるラベル。
///
/// コンテンツにラベルを挿入すると、そのラベルは空白を除く直前の要素に付きます。
/// 直前の要素はラベルと同じスコープ内になければならないため、例えば`[Hello #[<label>]]`と書いても動作しません。
///
/// ラベル付き要素は、そのラベルを使って[参照]($ref)したり、[検索]($query)したり、[スタイルを設定]($styling)したりできます。
///
/// 作成したラベルの名前は、[`str`]($str/#constructor)で取得できます。
///
/// # 例
/// ```example
/// #show <a>: set text(blue)
/// #show label("b"): set text(red)
///
/// = Heading <a>
/// *Strong* #label("b")
/// ```
///
/// # 構文 { #syntax }
/// この関数には専用の構文もあります。
/// 名前を山括弧で囲むことで、ラベルを作成できます。
/// この構文はマークアップ中とコード中のどちらでも動作します。
/// ラベルの名前には、文字、数字、`_`、`-`、`:`、`.`を使用できます。
/// ラベルは空にできません。
///
/// 専用の構文と関数呼び出しでは、構文上の扱いが異なることに注意してください。
/// 以下のコードの`[<a>]`は見出しを終わらせるため、見出しそのものに付きます。
/// 一方、`[#label("b")]`は見出しの一部であるため、見出しのテキストに付きます。
///
/// ```typ
/// // Equivalent to `#heading[Introduction] <a>`.
/// = Introduction <a>
///
/// // Equivalent to `#heading[Conclusion #label("b")]`.
/// = Conclusion #label("b")
/// ```
///
/// 現在、ラベルを要素に付けられるのはマークアップモードのみで、コードモードでは付けられません。
/// この点は将来変更される可能性があります。
#[ty(scope, cast)]
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub struct Label(PicoStr);

impl Label {
    /// Creates a label from an interned string.
    ///
    /// Returns `None` if the given string is empty.
    pub fn new(name: PicoStr) -> Option<Self> {
        const EMPTY: PicoStr = PicoStr::constant("");
        (name != EMPTY).then_some(Self(name))
    }

    /// Resolves the label to a string.
    pub fn resolve(self) -> ResolvedPicoStr {
        self.0.resolve()
    }

    /// Turns this label into its inner interned string.
    pub fn into_inner(self) -> PicoStr {
        self.0
    }
}

#[scope]
impl Label {
    /// 文字列からラベルを作成。
    #[func(constructor)]
    pub fn construct(
        /// ラベルの名前。
        ///
        /// [専用の構文](#syntax)とは異なり、このコンストラクターは、空でない文字列であれば特殊文字を含む名前でも受け付けます。
        name: Str,
    ) -> StrResult<Label> {
        if name.is_empty() {
            bail!("label name must not be empty");
        }

        Ok(Self(PicoStr::intern(name.as_str())))
    }
}

impl Repr for Label {
    fn repr(&self) -> EcoString {
        let resolved = self.resolve();
        if typst_syntax::is_valid_label_literal_id(&resolved) {
            eco_format!("<{resolved}>")
        } else {
            eco_format!("label({})", resolved.repr())
        }
    }
}

impl From<Label> for PicoStr {
    fn from(value: Label) -> Self {
        value.into_inner()
    }
}

/// Indicates that an element cannot be labelled.
pub trait Unlabellable {}
