use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Manager+Category")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Manager", "Category", feature = "Meta+XR+ImmersiveDebugger+Manager+Category")]
    struct Category {
        implements {
            crate::System::IEquatable_1<crate::Meta::XR::ImmersiveDebugger::Manager::Category>,
        }
        fields {
            pub Id: __il::Gc<__il::Il2CppString>,
            pub Item: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Hierarchy::Item>,
        }
        consts {
            DefaultCategoryName: &'static str = "Uncategorized";
        }
        methods {
            inst fn Equals_Category0(other: crate::Meta::XR::ImmersiveDebugger::Manager::Category) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn get_Label() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Uid() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
