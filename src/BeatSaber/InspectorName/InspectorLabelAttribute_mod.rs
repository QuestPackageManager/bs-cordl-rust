use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+InspectorName+InspectorLabelAttribute")]
cordl_type! {
    #[il2cpp("BeatSaber.InspectorName", "InspectorLabelAttribute", feature = "BeatSaber+InspectorName+InspectorLabelAttribute")]
    class InspectorLabelAttribute: crate::UnityEngine::PropertyAttribute {
        fields {
            pub CustomLabel: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(customLabel: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(customLabel: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
