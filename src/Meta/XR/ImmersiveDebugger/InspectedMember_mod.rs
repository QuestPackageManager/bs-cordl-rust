use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+InspectedMember")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger", "InspectedMember", feature = "Meta+XR+ImmersiveDebugger+InspectedMember")]
    class InspectedMember: crate::Meta::XR::ImmersiveDebugger::InspectedItemBase {
        fields {
            pub attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>,
            pub memberName: __il::Gc<__il::Il2CppString>,
            pub _editorSelectedGizmoIndex: i32,
            pub _SupportedGizmos_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<crate::Meta::XR::ImmersiveDebugger::DebugGizmoType>>,
            pub _MemberInfo_k__BackingField: __il::Gc<crate::System::Reflection::MemberInfo>,
        }
        consts {
            Flags: i32 = 62i32;
        }
        methods {
            inst fn Initialize();
            ctor fn New(member: __il::Gc<crate::System::Reflection::MemberInfo>);
            inst fn PopulateSupportedGizmos(supportedGizmos: __il::Gc<crate::System::Collections::Generic::List_1<crate::Meta::XR::ImmersiveDebugger::DebugGizmoType>>);
            inst fn _ctor(member: __il::Gc<crate::System::Reflection::MemberInfo>) = ".ctor";
            inst fn get_MemberInfo() -> __il::Gc<crate::System::Reflection::MemberInfo>;
            inst fn get_SupportedGizmos() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Meta::XR::ImmersiveDebugger::DebugGizmoType>>;
            inst fn set_MemberInfo(value: __il::Gc<crate::System::Reflection::MemberInfo>);
            inst fn set_SupportedGizmos(value: __il::Gc<crate::System::Collections::Generic::List_1<crate::Meta::XR::ImmersiveDebugger::DebugGizmoType>>);
        }
    }
}
