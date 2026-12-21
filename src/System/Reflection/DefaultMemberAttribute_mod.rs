use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+DefaultMemberAttribute")]
cordl_type! {
    #[il2cpp("System.Reflection", "DefaultMemberAttribute", feature = "System+Reflection+DefaultMemberAttribute")]
    class DefaultMemberAttribute: crate::System::Attribute {
        fields {
            pub _MemberName_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(memberName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(memberName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_MemberName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
