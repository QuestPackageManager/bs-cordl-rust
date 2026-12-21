use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+Internal+LookupId")]
cordl_type! {
    #[il2cpp("Zenject.Internal", "LookupId", feature = "Zenject+Internal+LookupId")]
    class LookupId: __il::Il2CppObject {
        fields {
            pub Provider: __il::Gc<crate::Zenject::IProvider>,
            pub BindingId: crate::Zenject::BindingId,
        }
        methods {
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_0();
            ctor fn New_IProvider_BindingId1(provider: __il::Gc<crate::Zenject::IProvider>, bindingId: crate::Zenject::BindingId);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IProvider_BindingId1(provider: __il::Gc<crate::Zenject::IProvider>, bindingId: crate::Zenject::BindingId) = ".ctor";
        }
    }
}
