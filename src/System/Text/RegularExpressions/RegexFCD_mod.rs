use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+RegexFCD")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "RegexFCD", feature = "System+Text+RegularExpressions+RegexFCD")]
    struct RegexFCD {
        fields {
            pub _fcStack: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Text::RegularExpressions::RegexFC>>>,
            pub _intStack: crate::System::Collections::Generic::ValueListBuilder_1<i32>,
            pub _skipAllChildren: bool,
            pub _skipchild: bool,
            pub _failed: bool,
        }
        methods {
            static fn AnchorFromType(_cordl_type: i32) -> i32;
            static fn Anchors(tree: __il::Gc<crate::System::Text::RegularExpressions::RegexTree>) -> i32;
            inst fn CalculateFC(NodeType: i32, node: __il::Gc<crate::System::Text::RegularExpressions::RegexNode>, CurIndex: i32);
            inst fn Dispose();
            inst fn FCIsEmpty() -> bool;
            static fn FirstChars(t: __il::Gc<crate::System::Text::RegularExpressions::RegexTree>) -> crate::System::Nullable_1<crate::System::Text::RegularExpressions::RegexPrefix>;
            inst fn IntIsEmpty() -> bool;
            inst fn PopFC() -> __il::Gc<crate::System::Text::RegularExpressions::RegexFC>;
            inst fn PopInt() -> i32;
            static fn Prefix(tree: __il::Gc<crate::System::Text::RegularExpressions::RegexTree>) -> crate::System::Text::RegularExpressions::RegexPrefix;
            inst fn PushFC(fc: __il::Gc<crate::System::Text::RegularExpressions::RegexFC>);
            inst fn PushInt(i: i32);
            inst fn RegexFCFromRegexTree(tree: __il::Gc<crate::System::Text::RegularExpressions::RegexTree>) -> __il::Gc<crate::System::Text::RegularExpressions::RegexFC>;
            inst fn SkipChild();
            inst fn TopFC() -> __il::Gc<crate::System::Text::RegularExpressions::RegexFC>;
            inst fn _ctor(intStack: crate::System::Span_1<i32>) = ".ctor";
        }
    }
}
