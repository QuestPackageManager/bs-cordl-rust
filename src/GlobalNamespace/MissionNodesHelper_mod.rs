use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionNodesHelper")]
cordl_type! {
    #[il2cpp("", "MissionNodesHelper", feature = "MissionNodesHelper")]
    class MissionNodesHelper: __il::Il2CppObject {
        methods {
            static fn CycleDetection_MissionNode0(node: __il::Gc<crate::GlobalNamespace::MissionNode>) -> bool = "CycleDetection";
            static fn CycleDetection_i32_Dictionary_2_1(node: __il::Gc<crate::GlobalNamespace::MissionNode>, layer: i32, layers: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::GlobalNamespace::MissionNode>, i32>>) -> bool = "CycleDetection";
            static fn FinalNodeIsFinal_HashSet_1_1(finalNode: __il::Gc<crate::GlobalNamespace::MissionNode>, node: __il::Gc<crate::GlobalNamespace::MissionNode>, visitedNodes: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::GlobalNamespace::MissionNode>>>) -> bool = "FinalNodeIsFinal";
            static fn FinalNodeIsFinal_MissionNode_MissionNode0(finalNode: __il::Gc<crate::GlobalNamespace::MissionNode>, rootNode: __il::Gc<crate::GlobalNamespace::MissionNode>) -> bool = "FinalNodeIsFinal";
            static fn GetAllNodesFromRoot(root: __il::Gc<crate::GlobalNamespace::MissionNode>) -> __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::GlobalNamespace::MissionNode>>>;
            ctor fn New();
            static fn VisitAllTree(node: __il::Gc<crate::GlobalNamespace::MissionNode>, visitedNodes: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::GlobalNamespace::MissionNode>>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
