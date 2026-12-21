use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+CompatibleComparer")]
cordl_type! {
    #[il2cpp("System.Collections", "CompatibleComparer", feature = "System+Collections+CompatibleComparer")]
    class CompatibleComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEqualityComparer,
        }
        fields {
            pub _hcp: __il::Gc<crate::System::Collections::IHashCodeProvider>,
            pub _comparer: __il::Gc<crate::System::Collections::IComparer>,
        }
        methods {
            inst fn Compare(a: __il::Gc<__il::Il2CppObject>, b: __il::Gc<__il::Il2CppObject>) -> i32;
            inst fn Equals(a: __il::Gc<__il::Il2CppObject>, b: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn GetHashCode(obj: __il::Gc<__il::Il2CppObject>) -> i32;
            ctor fn New(hashCodeProvider: __il::Gc<crate::System::Collections::IHashCodeProvider>, comparer: __il::Gc<crate::System::Collections::IComparer>);
            inst fn _ctor(hashCodeProvider: __il::Gc<crate::System::Collections::IHashCodeProvider>, comparer: __il::Gc<crate::System::Collections::IComparer>) = ".ctor";
            inst fn get_Comparer() -> __il::Gc<crate::System::Collections::IComparer>;
            inst fn get_HashCodeProvider() -> __il::Gc<crate::System::Collections::IHashCodeProvider>;
        }
    }
}
