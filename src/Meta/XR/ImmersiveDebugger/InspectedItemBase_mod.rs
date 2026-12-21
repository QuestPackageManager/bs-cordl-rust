use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+InspectedItemBase")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger", "InspectedItemBase", feature = "Meta+XR+ImmersiveDebugger+InspectedItemBase")]
    class InspectedItemBase: __il::Il2CppObject {
        fields {
            pub enabled: bool,
            pub typeName: __il::Gc<__il::Il2CppString>,
            pub _Valid_k__BackingField: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Valid() -> bool;
            inst fn get_Visible() -> bool;
            inst fn set_Valid(value: bool);
        }
    }
}
