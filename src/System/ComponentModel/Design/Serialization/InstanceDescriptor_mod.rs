use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+Design+Serialization+InstanceDescriptor")]
cordl_type! {
    #[il2cpp("System.ComponentModel.Design.Serialization", "InstanceDescriptor", feature = "System+ComponentModel+Design+Serialization+InstanceDescriptor")]
    class InstanceDescriptor: __il::Il2CppObject {
        fields {
            pub _Arguments_k__BackingField: __il::Gc<crate::System::Collections::ICollection>,
            pub _IsComplete_k__BackingField: bool,
            pub _MemberInfo_k__BackingField: __il::Gc<crate::System::Reflection::MemberInfo>,
        }
        methods {
            inst fn Invoke() -> __il::Gc<__il::Il2CppObject>;
            ctor fn New_MemberInfo_ICollection0(member: __il::Gc<crate::System::Reflection::MemberInfo>, arguments: __il::Gc<crate::System::Collections::ICollection>);
            ctor fn New__cordl_bool1(member: __il::Gc<crate::System::Reflection::MemberInfo>, arguments: __il::Gc<crate::System::Collections::ICollection>, isComplete: bool);
            inst fn _ctor_MemberInfo_ICollection0(member: __il::Gc<crate::System::Reflection::MemberInfo>, arguments: __il::Gc<crate::System::Collections::ICollection>) = ".ctor";
            inst fn _ctor__cordl_bool1(member: __il::Gc<crate::System::Reflection::MemberInfo>, arguments: __il::Gc<crate::System::Collections::ICollection>, isComplete: bool) = ".ctor";
            inst fn get_Arguments() -> __il::Gc<crate::System::Collections::ICollection>;
            inst fn get_MemberInfo() -> __il::Gc<crate::System::Reflection::MemberInfo>;
        }
    }
}
