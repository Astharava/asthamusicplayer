/**
 * Fixed strings for the Japanese text check and its tests.
 * They are diagnostic samples and are never shown as library content.
 */
export const TEXT_SAMPLES = [
  { label: "Japanese artist", text: "アトラスサウンドチーム" },
  { label: "Japanese album", text: "ペルソナ３ リロード オリジナル・サウンドトラック" },
  { label: "Japanese title", text: "君の記憶" },
  { label: "Hiragana and kanji", text: "ひらがなと漢字の表示確認、鬱蒼と翳る薔薇の庭。" },
  { label: "English title", text: "Memories of You -Reload-" },
  { label: "English album", text: "Persona 3 Reload Original Soundtrack" },
  { label: "Mixed script", text: "ペルソナ3 Reload - Memories of You" },
  { label: "Full-width punctuation and Latin", text: "「ＡＳＴＨＡ」！？（１２３）・ー～、。" },
  { label: "Half-width katakana", text: "ﾒﾓﾘｰｽﾞ ｵﾌﾞ ﾕｰ ﾊﾟﾋﾟﾌﾟﾍﾟﾎﾟ｡｢｣" },
  { label: "Symbols", text: "♪ ☆ ★ 〒 々 〆 → ※ ○ ●" },
  { label: "Decomposed dakuten", text: "か\u3099き\u3099く\u3099" },
  {
    label: "Long title",
    text: "いつか見た夏の終わりの空に響いていた遠い記憶の中の小さな約束と、それでも歩き続ける僕らのための長い長い物語 ～Original Soundtrack Version～",
  },
] as const;
