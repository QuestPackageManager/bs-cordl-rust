use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+ElementTryParser_1")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "ElementTryParser`1", feature = "System+Net+Http+Headers+ElementTryParser_1")]
    class ElementTryParser_1<T>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(lexer: __il::Gc<crate::System::Net::Http::Headers::Lexer>, parsedValue: __il::ByRefMut<T>, token: __il::ByRefMut<crate::System::Net::Http::Headers::Token>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
