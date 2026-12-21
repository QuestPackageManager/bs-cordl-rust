use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CommandBufferOwners")]
cordl_type! {
    #[il2cpp("", "CommandBufferOwners", feature = "CommandBufferOwners")]
    class CommandBufferOwners: __il::Il2CppObject {
        fields {
            pub _owners: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::Object>>>,
            pub commandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
        }
        methods {
            inst fn AddOwner(owner: __il::Gc<crate::UnityEngine::Object>);
            inst fn ContainsOwner(owner: __il::Gc<crate::UnityEngine::Object>) -> bool;
            ctor fn New();
            inst fn RemoveOwner(owner: __il::Gc<crate::UnityEngine::Object>);
            inst fn _ctor() = ".ctor";
            inst fn get_NumberOfOwners() -> i32;
        }
    }
}
