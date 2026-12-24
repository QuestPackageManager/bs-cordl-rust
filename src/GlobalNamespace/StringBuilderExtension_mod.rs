use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StringBuilderExtension")]
cordl_type! {
    #[il2cpp("", "StringBuilderExtension", feature = "StringBuilderExtension")]
    class StringBuilderExtension: __il::Il2CppObject {
        consts {
            kCharZero: __il::Il2CppChar = __il::Il2CppChar('0' as u16);
        }
        methods {
            static fn AppendNumber_i32_0(sb: __il::Gc<crate::System::Text::StringBuilder>, number: i32) = "AppendNumber";
            static fn AppendNumber_u32__cordl_bool1(sb: __il::Gc<crate::System::Text::StringBuilder>, uNumber: u32, isNegative: bool) = "AppendNumber";
            static fn Swap(sb: __il::Gc<crate::System::Text::StringBuilder>, startIndex: i32, endIndex: i32);
        }
    }
}
