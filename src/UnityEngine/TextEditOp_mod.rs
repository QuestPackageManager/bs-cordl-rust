use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextEditOp")]
cordl_type! {
    #[il2cpp("UnityEngine", "TextEditOp")]
    enum TextEditOp: i32 {
        MoveLeft = 0i32,
        MoveRight = 1i32,
        MoveUp = 2i32,
        MoveDown = 3i32,
        MoveLineStart = 4i32,
        MoveLineEnd = 5i32,
        MoveTextStart = 6i32,
        MoveTextEnd = 7i32,
        MovePageUp = 8i32,
        MovePageDown = 9i32,
        MoveGraphicalLineStart = 10i32,
        MoveGraphicalLineEnd = 11i32,
        MoveWordLeft = 12i32,
        MoveWordRight = 13i32,
        MoveParagraphForward = 14i32,
        MoveParagraphBackward = 15i32,
        MoveToStartOfNextWord = 16i32,
        MoveToEndOfPreviousWord = 17i32,
        Delete = 18i32,
        Backspace = 19i32,
        DeleteWordBack = 20i32,
        DeleteWordForward = 21i32,
        DeleteLineBack = 22i32,
        Cut = 23i32,
        Paste = 24i32,
        ScrollStart = 25i32,
        ScrollEnd = 26i32,
        ScrollPageUp = 27i32,
        ScrollPageDown = 28i32,
    }
}
