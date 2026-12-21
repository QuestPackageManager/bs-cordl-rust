use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+ExcludeFromBurstCompatTestingAttribute")]
cordl_type! {
    #[il2cpp("Unity.Collections", "ExcludeFromBurstCompatTestingAttribute", feature = "Unity+Collections+ExcludeFromBurstCompatTestingAttribute")]
    class ExcludeFromBurstCompatTestingAttribute: crate::System::Attribute {
        fields {
            pub _Reason_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(_reason: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(_reason: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Reason() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Reason(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
