use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+PropertyAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine", "PropertyAttribute", feature = "UnityEngine+PropertyAttribute")]
    class PropertyAttribute: crate::System::Attribute, contract = PropertyAttribute_Methods {
        fields {
            pub _order_k__BackingField: i32,
            pub _applyToCollection_k__BackingField: bool,
        }
        methods {
            ctor fn New_0();
            ctor fn New__cordl_bool1(applyToCollection: bool);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor__cordl_bool1(applyToCollection: bool) = ".ctor";
            inst fn set_order(value: i32);
        }
    }
}
