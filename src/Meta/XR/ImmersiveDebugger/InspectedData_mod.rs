use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+InspectedData")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger", "InspectedData", feature = "Meta+XR+ImmersiveDebugger+InspectedData")]
    class InspectedData: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub DisplayName: __il::Gc<__il::Il2CppString>,
            pub InspectedMembers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::InspectedMember>>>,
        }
        methods {
            inst fn ExtractTypesFromInspectedMembers() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
