use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+DeleteMemberBinder")]
cordl_type! {
    #[il2cpp("System.Dynamic", "DeleteMemberBinder", feature = "System+Dynamic+DeleteMemberBinder")]
    class DeleteMemberBinder: crate::System::Dynamic::DynamicMetaObjectBinder, contract = DeleteMemberBinder_Methods {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IgnoreCase_k__BackingField: bool,
        }
        methods {
            inst fn Bind(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            inst fn FallbackDeleteMember_DynamicMetaObject0(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject> = "FallbackDeleteMember";
            abstract(9) fn FallbackDeleteMember_DynamicMetaObject1(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, errorSuggestion: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject> = "FallbackDeleteMember";
            inst fn get_IgnoreCase() -> bool;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
