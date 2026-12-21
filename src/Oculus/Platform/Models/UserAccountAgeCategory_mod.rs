use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+UserAccountAgeCategory")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "UserAccountAgeCategory", feature = "Oculus+Platform+Models+UserAccountAgeCategory")]
    class UserAccountAgeCategory: __il::Il2CppObject {
        fields {
            pub AgeCategory: crate::Oculus::Platform::AccountAgeCategory,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
