use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+RegexParser")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "RegexParser", feature = "System+Text+RegularExpressions+RegexParser")]
    class RegexParser: __il::Il2CppObject {
        fields {
            pub _stack: __il::Gc<crate::System::Text::RegularExpressions::RegexNode>,
            pub _group: __il::Gc<crate::System::Text::RegularExpressions::RegexNode>,
            pub _alternation: __il::Gc<crate::System::Text::RegularExpressions::RegexNode>,
            pub _concatenation: __il::Gc<crate::System::Text::RegularExpressions::RegexNode>,
            pub _unit: __il::Gc<crate::System::Text::RegularExpressions::RegexNode>,
            pub _pattern: __il::Gc<__il::Il2CppString>,
            pub _currentPos: i32,
            pub _culture: __il::Gc<crate::System::Globalization::CultureInfo>,
            pub _autocap: i32,
            pub _capcount: i32,
            pub _captop: i32,
            pub _capsize: i32,
            pub _caps: __il::Gc<crate::System::Collections::Hashtable>,
            pub _capnames: __il::Gc<crate::System::Collections::Hashtable>,
            pub _capnumlist: __il::Gc<__il::Il2CppArray<i32>>,
            pub _capnamelist: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub _options: crate::System::Text::RegularExpressions::RegexOptions,
            pub _optionsStack: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::Text::RegularExpressions::RegexOptions>>,
            pub _ignoreNextParen: bool,
        }
        methods {
            inst fn AddAlternate();
            inst fn AddConcatenate_1() = "AddConcatenate";
            inst fn AddConcatenate__cordl_bool_i32_i32_2(lazy: bool, min: i32, max: i32) = "AddConcatenate";
            inst fn AddConcatenate_i32_i32__cordl_bool0(pos: i32, cch: i32, isReplacement: bool) = "AddConcatenate";
            inst fn AddGroup();
            inst fn AddUnitNode(node: __il::Gc<crate::System::Text::RegularExpressions::RegexNode>);
            inst fn AddUnitNotone(ch: __il::Il2CppChar);
            inst fn AddUnitOne(ch: __il::Il2CppChar);
            inst fn AddUnitSet(cc: __il::Gc<__il::Il2CppString>);
            inst fn AddUnitType(_cordl_type: i32);
            inst fn AssignNameSlots();
            inst fn CaptureSlotFromName(capname: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn CharAt(i: i32) -> __il::Il2CppChar;
            inst fn CharsRight() -> i32;
            inst fn CountCaptures();
            inst fn EmptyOptionsStack() -> bool;
            inst fn EmptyStack() -> bool;
            static fn HexDigit(ch: __il::Il2CppChar) -> i32;
            inst fn IsCaptureName(capname: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn IsCaptureSlot(i: i32) -> bool;
            inst fn IsOnlyTopOption(option: crate::System::Text::RegularExpressions::RegexOptions) -> bool;
            static fn IsQuantifier(ch: __il::Il2CppChar) -> bool;
            static fn IsSpace(ch: __il::Il2CppChar) -> bool;
            static fn IsSpecial(ch: __il::Il2CppChar) -> bool;
            static fn IsStopperX(ch: __il::Il2CppChar) -> bool;
            inst fn IsTrueQuantifier() -> bool;
            inst fn MakeException(message: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::ArgumentException>;
            inst fn MoveLeft();
            inst fn MoveRight_0() = "MoveRight";
            inst fn MoveRight_i32_1(i: i32) = "MoveRight";
            ctor fn New(culture: __il::Gc<crate::System::Globalization::CultureInfo>);
            inst fn NoteCaptureName(name: __il::Gc<__il::Il2CppString>, pos: i32);
            inst fn NoteCaptureSlot(i: i32, pos: i32);
            inst fn NoteCaptures(caps: __il::Gc<crate::System::Collections::Hashtable>, capsize: i32, capnames: __il::Gc<crate::System::Collections::Hashtable>);
            static fn OptionFromCode(ch: __il::Il2CppChar) -> crate::System::Text::RegularExpressions::RegexOptions;
            static fn Parse(re: __il::Gc<__il::Il2CppString>, op: crate::System::Text::RegularExpressions::RegexOptions) -> __il::Gc<crate::System::Text::RegularExpressions::RegexTree>;
            inst fn ParseProperty() -> __il::Gc<__il::Il2CppString>;
            static fn ParseReplacement(rep: __il::Gc<__il::Il2CppString>, caps: __il::Gc<crate::System::Collections::Hashtable>, capsize: i32, capnames: __il::Gc<crate::System::Collections::Hashtable>, op: crate::System::Text::RegularExpressions::RegexOptions) -> __il::Gc<crate::System::Text::RegularExpressions::RegexReplacement>;
            inst fn PopGroup();
            inst fn PopKeepOptions();
            inst fn PopOptions();
            inst fn PushGroup();
            inst fn PushOptions();
            inst fn Reset(topopts: crate::System::Text::RegularExpressions::RegexOptions);
            inst fn RightCharMoveRight() -> __il::Il2CppChar;
            inst fn RightChar_0() -> __il::Il2CppChar = "RightChar";
            inst fn RightChar_i32_1(i: i32) -> __il::Il2CppChar = "RightChar";
            inst fn ScanBackslash(scanOnly: bool) -> __il::Gc<crate::System::Text::RegularExpressions::RegexNode>;
            inst fn ScanBasicBackslash(scanOnly: bool) -> __il::Gc<crate::System::Text::RegularExpressions::RegexNode>;
            inst fn ScanBlank();
            inst fn ScanCapname() -> __il::Gc<__il::Il2CppString>;
            inst fn ScanCharClass(caseInsensitive: bool, scanOnly: bool) -> __il::Gc<crate::System::Text::RegularExpressions::RegexCharClass>;
            inst fn ScanCharEscape() -> __il::Il2CppChar;
            inst fn ScanControl() -> __il::Il2CppChar;
            inst fn ScanDecimal() -> i32;
            inst fn ScanDollar() -> __il::Gc<crate::System::Text::RegularExpressions::RegexNode>;
            inst fn ScanGroupOpen() -> __il::Gc<crate::System::Text::RegularExpressions::RegexNode>;
            inst fn ScanHex(c: i32) -> __il::Il2CppChar;
            inst fn ScanOctal() -> __il::Il2CppChar;
            inst fn ScanOptions();
            inst fn ScanRegex() -> __il::Gc<crate::System::Text::RegularExpressions::RegexNode>;
            inst fn ScanReplacement() -> __il::Gc<crate::System::Text::RegularExpressions::RegexNode>;
            inst fn SetPattern(Re: __il::Gc<__il::Il2CppString>);
            inst fn StartGroup(openGroup: __il::Gc<crate::System::Text::RegularExpressions::RegexNode>);
            inst fn Textpos() -> i32;
            inst fn Textto(pos: i32);
            inst fn TypeFromCode(ch: __il::Il2CppChar) -> i32;
            inst fn Unit() -> __il::Gc<crate::System::Text::RegularExpressions::RegexNode>;
            inst fn UseOptionE() -> bool;
            inst fn UseOptionI() -> bool;
            inst fn UseOptionM() -> bool;
            inst fn UseOptionN() -> bool;
            inst fn UseOptionS() -> bool;
            inst fn UseOptionX() -> bool;
            inst fn _ctor(culture: __il::Gc<crate::System::Globalization::CultureInfo>) = ".ctor";
        }
    }
}
