use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+CaseInsensitiveComparer")]
cordl_type! {
    #[il2cpp("System.Collections", "CaseInsensitiveComparer", feature = "System+Collections+CaseInsensitiveComparer")]
    class CaseInsensitiveComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::IComparer,
        }
        fields {
            pub _compareInfo: __il::Gc<crate::System::Globalization::CompareInfo>,
        }
        methods {
            inst fn Compare(a: __il::Gc<__il::Il2CppObject>, b: __il::Gc<__il::Il2CppObject>) -> i32;
            ctor fn New_0();
            ctor fn New_CultureInfo1(culture: __il::Gc<crate::System::Globalization::CultureInfo>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_CultureInfo1(culture: __il::Gc<crate::System::Globalization::CultureInfo>) = ".ctor";
        }
    }
}
