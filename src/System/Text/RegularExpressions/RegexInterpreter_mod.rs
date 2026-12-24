use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+RegexInterpreter")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "RegexInterpreter", feature = "System+Text+RegularExpressions+RegexInterpreter")]
    class RegexInterpreter: crate::System::Text::RegularExpressions::RegexRunner {
        fields {
            pub _code: __il::Gc<crate::System::Text::RegularExpressions::RegexCode>,
            pub _culture: __il::Gc<crate::System::Globalization::CultureInfo>,
            pub _operator: i32,
            pub _codepos: i32,
            pub _rightToLeft: bool,
            pub _caseInsensitive: bool,
        }
        methods {
            inst fn Advance(i: i32);
            inst fn Backtrack();
            inst fn Backwardnext();
            inst fn Bump() -> i32;
            inst fn CharAt(j: i32) -> __il::Il2CppChar;
            virtual(5) fn FindFirstChar() -> bool;
            inst fn Forwardcharnext() -> __il::Il2CppChar;
            inst fn Forwardchars() -> i32;
            virtual(4) fn Go();
            inst fn Goto(newpos: i32);
            virtual(6) fn InitTrackCount();
            inst fn Leftchars() -> i32;
            ctor fn New(code: __il::Gc<crate::System::Text::RegularExpressions::RegexCode>, culture: __il::Gc<crate::System::Globalization::CultureInfo>);
            inst fn Operand(i: i32) -> i32;
            inst fn Operator() -> i32;
            inst fn Refmatch(index: i32, len: i32) -> bool;
            inst fn Rightchars() -> i32;
            inst fn SetOperator(op: i32);
            inst fn StackPeek_0() -> i32 = "StackPeek";
            inst fn StackPeek_i32_1(i: i32) -> i32 = "StackPeek";
            inst fn StackPop_0() = "StackPop";
            inst fn StackPop_i32_1(framesize: i32) = "StackPop";
            inst fn StackPush_i32_0(I1: i32) = "StackPush";
            inst fn StackPush_i32_1(I1: i32, I2: i32) = "StackPush";
            inst fn Stringmatch(str: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn Textpos() -> i32;
            inst fn Textstart() -> i32;
            inst fn Textto(newpos: i32);
            inst fn TrackPeek_0() -> i32 = "TrackPeek";
            inst fn TrackPeek_i32_1(i: i32) -> i32 = "TrackPeek";
            inst fn TrackPop_0() = "TrackPop";
            inst fn TrackPop_i32_1(framesize: i32) = "TrackPop";
            inst fn TrackPush2_i32_0(I1: i32) = "TrackPush2";
            inst fn TrackPush2_i32_1(I1: i32, I2: i32) = "TrackPush2";
            inst fn TrackPush_0() = "TrackPush";
            inst fn TrackPush_i32_1(I1: i32) = "TrackPush";
            inst fn TrackPush_i32_i32_2(I1: i32, I2: i32) = "TrackPush";
            inst fn TrackPush_i32_i32_i32_3(I1: i32, I2: i32, I3: i32) = "TrackPush";
            inst fn Trackpos() -> i32;
            inst fn Trackto(newpos: i32);
            inst fn _ctor(code: __il::Gc<crate::System::Text::RegularExpressions::RegexCode>, culture: __il::Gc<crate::System::Globalization::CultureInfo>) = ".ctor";
        }
    }
}
