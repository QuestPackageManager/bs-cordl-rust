use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+RegexWriter")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "RegexWriter", feature = "System+Text+RegularExpressions+RegexWriter")]
    struct RegexWriter {
        fields {
            pub _emitted: crate::System::Collections::Generic::ValueListBuilder_1<i32>,
            pub _intStack: crate::System::Collections::Generic::ValueListBuilder_1<i32>,
            pub _stringHash: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, i32>>,
            pub _stringTable: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub _caps: __il::Gc<crate::System::Collections::Hashtable>,
            pub _trackCount: i32,
        }
        methods {
            inst fn Dispose();
            inst fn EmitFragment(nodetype: i32, node: __il::Gc<crate::System::Text::RegularExpressions::RegexNode>, curIndex: i32);
            inst fn Emit_i32_0(op: i32) = "Emit";
            inst fn Emit_i32_1(op: i32, opd1: i32) = "Emit";
            inst fn Emit_i32_i32_2(op: i32, opd1: i32, opd2: i32) = "Emit";
            inst fn MapCapnum(capnum: i32) -> i32;
            inst fn PatchJump(offset: i32, jumpDest: i32);
            inst fn RegexCodeFromRegexTree(tree: __il::Gc<crate::System::Text::RegularExpressions::RegexTree>) -> __il::Gc<crate::System::Text::RegularExpressions::RegexCode>;
            inst fn StringCode(str: __il::Gc<__il::Il2CppString>) -> i32;
            static fn Write(tree: __il::Gc<crate::System::Text::RegularExpressions::RegexTree>) -> __il::Gc<crate::System::Text::RegularExpressions::RegexCode>;
            inst fn _ctor(emittedSpan: crate::System::Span_1<i32>, intStackSpan: crate::System::Span_1<i32>) = ".ctor";
        }
    }
}
