use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Specialized+CompatibleComparer")]
cordl_type! {
    #[il2cpp("System.Collections.Specialized", "CompatibleComparer", feature = "System+Collections+Specialized+CompatibleComparer")]
    class CompatibleComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEqualityComparer,
        }
        fields {
            pub _comparer: __il::Gc<crate::System::Collections::IComparer>,
            pub _hcp: __il::Gc<crate::System::Collections::IHashCodeProvider>,
        }
        methods {
            inst fn Equals(a: __il::Gc<__il::Il2CppObject>, b: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn GetHashCode(obj: __il::Gc<__il::Il2CppObject>) -> i32;
            ctor fn New(comparer: __il::Gc<crate::System::Collections::IComparer>, hashCodeProvider: __il::Gc<crate::System::Collections::IHashCodeProvider>);
            inst fn _ctor(comparer: __il::Gc<crate::System::Collections::IComparer>, hashCodeProvider: __il::Gc<crate::System::Collections::IHashCodeProvider>) = ".ctor";
            inst fn get_Comparer() -> __il::Gc<crate::System::Collections::IComparer>;
            static fn get_DefaultComparer() -> __il::Gc<crate::System::Collections::IComparer>;
            static fn get_DefaultHashCodeProvider() -> __il::Gc<crate::System::Collections::IHashCodeProvider>;
            inst fn get_HashCodeProvider() -> __il::Gc<crate::System::Collections::IHashCodeProvider>;
        }
    }
}
