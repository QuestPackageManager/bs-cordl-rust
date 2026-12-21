use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+LanguagePackInfo")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "LanguagePackInfo", feature = "Oculus+Platform+Models+LanguagePackInfo")]
    class LanguagePackInfo: __il::Il2CppObject {
        fields {
            pub EnglishName: __il::Gc<__il::Il2CppString>,
            pub NativeName: __il::Gc<__il::Il2CppString>,
            pub Tag: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
