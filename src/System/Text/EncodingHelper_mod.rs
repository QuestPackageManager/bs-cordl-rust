use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+EncodingHelper")]
cordl_type! {
    #[il2cpp("System.Text", "EncodingHelper", feature = "System+Text+EncodingHelper")]
    class EncodingHelper: __il::Il2CppObject {
        methods {
            static fn GetDefaultEncoding() -> __il::Gc<crate::System::Text::Encoding>;
            static fn InternalCodePage(code_page: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppString>;
            static fn InvokeI18N(name: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn get_UTF8Unmarked() -> __il::Gc<crate::System::Text::Encoding>;
        }
    }
}
