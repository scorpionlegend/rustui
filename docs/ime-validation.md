# Real IME Composition Validation (Manual)

This validation requires a machine with an enabled CJK IME. It cannot be fully automated in headless CI.

## Scope
- Windows TSF
- macOS NSTextInputClient
- Linux IMContext

## Checklist
1. Enable a CJK IME (e.g. Microsoft Japanese/Chinese IME, macOS Pinyin/Kana, Linux IBus/Fcitx).
2. Focus an OpenWrite-backed editor field.
3. Start composition (type phonetic keys) and confirm preedit/marked text renders inline.
4. Move candidate selection and confirm composition updates.
5. Commit composition and confirm final text is inserted once (no duplicate plain text).
6. Cancel composition (Esc) and confirm preedit is removed without committing.
7. Verify backspace/delete during composition behaves per platform expectation.
8. Verify caret/selection position is correct before, during, and after composition.
9. Verify IME candidate window placement follows caret_rect() (candidate box tracks caret during composition/movement).
10. Repeat in a second ETUI text input/context.

## Status
- Automated unit/integration coverage exists for IME event handling in `etui-openwrite`.
- Real enabled-IME desktop validation: pending manual run on Windows/macOS/Linux.
