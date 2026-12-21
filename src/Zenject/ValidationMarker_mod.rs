use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ValidationMarker")]
cordl_type! {
    #[il2cpp("Zenject", "ValidationMarker", feature = "Zenject+ValidationMarker")]
    class ValidationMarker: __il::Il2CppObject {
        fields {
            pub _InstantiateFailed_k__BackingField: bool,
            pub _MarkedType_k__BackingField: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New_Type1(markedType: __il::Gc<crate::System::Type>);
            ctor fn New__cordl_bool0(markedType: __il::Gc<crate::System::Type>, instantiateFailed: bool);
            inst fn _ctor_Type1(markedType: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn _ctor__cordl_bool0(markedType: __il::Gc<crate::System::Type>, instantiateFailed: bool) = ".ctor";
            inst fn get_InstantiateFailed() -> bool;
            inst fn get_MarkedType() -> __il::Gc<crate::System::Type>;
            inst fn set_InstantiateFailed(value: bool);
            inst fn set_MarkedType(value: __il::Gc<crate::System::Type>);
        }
    }
}
