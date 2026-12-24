use crate::__cordl::prelude::*;
// The parent, `crate::Meta::XR::ImmersiveDebugger::Hierarchy::Item_1<TargetType>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Hierarchy+ItemWithChildren_3")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Hierarchy", "ItemWithChildren`3", feature = "Meta+XR+ImmersiveDebugger+Hierarchy+ItemWithChildren_3")]
    class ItemWithChildren_3<TargetType, ChildType, ChildTargetType>: crate::Meta::XR::ImmersiveDebugger::Hierarchy::Item_1<TargetType>, parent_fields = 0x39 {
        __cordl_parent__owner: TargetType,
    }, contract = ItemWithChildren_3_Methods {
        fields {
            pub _children: __il::Gc<crate::System::Collections::Generic::List_1<ChildType>>,
        }
        methods {
            virtual(14) fn BuildChildren();
            inst fn BuildChildrenInternal();
            virtual(15) fn ClearChildren();
            inst fn ClearDirtyChildren();
            abstract(17) fn CompareChildren(lhs: ChildTargetType, rhs: ChildTargetType) -> bool;
            virtual(11) fn ComputeNeedsRefresh() -> bool;
            virtual(9) fn ComputeNumberOfChildren() -> i32;
            abstract(18) fn FetchExpectedChildren() -> __il::Gc<__il::Il2CppArray<ChildTargetType>>;
            inst fn GetChild(target: ChildTargetType) -> ChildType;
            inst fn MarkChildrenDirty();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
