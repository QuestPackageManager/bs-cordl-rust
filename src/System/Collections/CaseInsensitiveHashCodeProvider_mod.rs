use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+CaseInsensitiveHashCodeProvider")]
cordl_type! {
    #[il2cpp("System.Collections", "CaseInsensitiveHashCodeProvider", feature = "System+Collections+CaseInsensitiveHashCodeProvider")]
    class CaseInsensitiveHashCodeProvider: __il::Il2CppObject {
        implements {
            crate::System::Collections::IHashCodeProvider,
        }
        fields {
            pub _compareInfo: __il::Gc<crate::System::Globalization::CompareInfo>,
        }
        methods {
            inst fn GetHashCode(obj: __il::Gc<__il::Il2CppObject>) -> i32;
            ctor fn New_0();
            ctor fn New_CultureInfo1(culture: __il::Gc<crate::System::Globalization::CultureInfo>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_CultureInfo1(culture: __il::Gc<crate::System::Globalization::CultureInfo>) = ".ctor";
        }
    }
}
