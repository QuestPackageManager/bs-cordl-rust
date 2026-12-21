use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Hierarchy+ItemWithChildren_3")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Hierarchy", "ItemWithChildren`3", feature = "Meta+XR+ImmersiveDebugger+Hierarchy+ItemWithChildren_3")]
    class ItemWithChildren_3<TargetType, ChildType, ChildTargetType>: crate::Meta::XR::ImmersiveDebugger::Hierarchy::Item_1<TargetType> {
        fields {
            pub _children: __il::Gc<crate::System::Collections::Generic::List_1<ChildType>>,
        }
        methods {
            virtual(14) fn BuildChildren();
            inst fn BuildChildrenInternal();
            virtual(15) fn ClearChildren();
            inst fn ClearDirtyChildren();
            virtual(17) fn CompareChildren(lhs: ChildTargetType, rhs: ChildTargetType) -> bool;
            virtual(11) fn ComputeNeedsRefresh() -> bool;
            virtual(9) fn ComputeNumberOfChildren() -> i32;
            virtual(18) fn FetchExpectedChildren() -> __il::Gc<__il::Il2CppArray<ChildTargetType>>;
            inst fn GetChild(target: ChildTargetType) -> ChildType;
            inst fn MarkChildrenDirty();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
