use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+Internal+PropertyBagLazyInitialization")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "PropertyBagLazyInitialization", feature = "Unity+Properties+Internal+PropertyBagLazyInitialization")]
    class PropertyBagLazyInitialization: __il::Il2CppObject {
        methods {
            static fn AddLazyRegistration(_cordl_type: __il::Gc<crate::System::Type>, registration: __il::Gc<crate::System::Func_1<__il::Gc<crate::Unity::Properties::IPropertyBag>>>);
            static fn HasLazyRegistration(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn RemoveRegistration(_cordl_type: __il::Gc<crate::System::Type>);
            static fn TryGetRegistrationDelegate(_cordl_type: __il::Gc<crate::System::Type>, registrationDelegate: __il::ByRefMut<__il::Gc<crate::System::Func_1<__il::Gc<crate::Unity::Properties::IPropertyBag>>>>) -> bool;
        }
    }
}
