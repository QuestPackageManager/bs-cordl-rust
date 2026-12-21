use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+MemberInfoSerializationHolder")]
cordl_type! {
    #[il2cpp("System.Reflection", "MemberInfoSerializationHolder", feature = "System+Reflection+MemberInfoSerializationHolder")]
    class MemberInfoSerializationHolder: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Serialization::IObjectReference,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub m_memberName: __il::Gc<__il::Il2CppString>,
            pub m_reflectedType: __il::Gc<crate::System::RuntimeType>,
            pub m_signature: __il::Gc<__il::Il2CppString>,
            pub m_signature2: __il::Gc<__il::Il2CppString>,
            pub m_memberType: crate::System::Reflection::MemberTypes,
            pub m_info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>,
        }
        methods {
            virtual(6) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            virtual(7) fn GetRealObject(context: crate::System::Runtime::Serialization::StreamingContext) -> __il::Gc<__il::Il2CppObject>;
            static fn GetSerializationInfo_Il2CppString_MemberTypes_Il2CppArray1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, name: __il::Gc<__il::Il2CppString>, reflectedClass: __il::Gc<crate::System::RuntimeType>, signature: __il::Gc<__il::Il2CppString>, signature2: __il::Gc<__il::Il2CppString>, _cordl_type: crate::System::Reflection::MemberTypes, genericArguments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) = "GetSerializationInfo";
            static fn GetSerializationInfo_MemberTypes0(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, name: __il::Gc<__il::Il2CppString>, reflectedClass: __il::Gc<crate::System::RuntimeType>, signature: __il::Gc<__il::Il2CppString>, _cordl_type: crate::System::Reflection::MemberTypes) = "GetSerializationInfo";
            ctor fn New(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
