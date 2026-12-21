use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+MissingPropertyBagException")]
cordl_type! {
    #[il2cpp("Unity.Properties", "MissingPropertyBagException", feature = "Unity+Properties+MissingPropertyBagException")]
    class MissingPropertyBagException: crate::System::Exception {
        fields {
            pub _Type_k__BackingField: __il::Gc<crate::System::Type>,
        }
        methods {
            static fn GetMessageForType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
