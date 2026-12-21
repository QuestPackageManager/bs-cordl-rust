use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+StringBuilderCache")]
cordl_type! {
    #[il2cpp("System.Text", "StringBuilderCache", feature = "System+Text+StringBuilderCache")]
    class StringBuilderCache: __il::Il2CppObject {
        methods {
            static fn Acquire(capacity: i32) -> __il::Gc<crate::System::Text::StringBuilder>;
            static fn GetStringAndRelease(sb: __il::Gc<crate::System::Text::StringBuilder>) -> __il::Gc<__il::Il2CppString>;
            static fn Release(sb: __il::Gc<crate::System::Text::StringBuilder>);
        }
    }
}
