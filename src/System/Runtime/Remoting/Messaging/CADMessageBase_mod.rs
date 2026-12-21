use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+CADMessageBase")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "CADMessageBase", feature = "System+Runtime+Remoting+Messaging+CADMessageBase")]
    class CADMessageBase: __il::Il2CppObject {
        fields {
            pub _args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub _serializedArgs: __il::Gc<__il::Il2CppArray<u8>>,
            pub _propertyCount: i32,
            pub _callContext: __il::Gc<crate::System::Runtime::Remoting::Messaging::CADArgHolder>,
            pub serializedMethod: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn GetLogicalCallContext(args: __il::Gc<crate::System::Collections::ArrayList>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>;
            inst fn GetMethod() -> __il::Gc<crate::System::Reflection::MethodBase>;
            static fn GetSignature(methodBase: __il::Gc<crate::System::Reflection::MethodBase>, load: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
            static fn IsPossibleToIgnoreMarshal(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn MarshalArgument(arg: __il::Gc<__il::Il2CppObject>, args: __il::ByRefMut<__il::Gc<crate::System::Collections::ArrayList>>) -> __il::Gc<__il::Il2CppObject>;
            inst fn MarshalArguments(arguments: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, args: __il::ByRefMut<__il::Gc<crate::System::Collections::ArrayList>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            static fn MarshalProperties(dict: __il::Gc<crate::System::Collections::IDictionary>, args: __il::ByRefMut<__il::Gc<crate::System::Collections::ArrayList>>) -> i32;
            ctor fn New(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodMessage>);
            inst fn SaveLogicalCallContext(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodMessage>, serializeList: __il::ByRefMut<__il::Gc<crate::System::Collections::ArrayList>>);
            inst fn UnmarshalArgument(arg: __il::Gc<__il::Il2CppObject>, args: __il::Gc<crate::System::Collections::ArrayList>) -> __il::Gc<__il::Il2CppObject>;
            inst fn UnmarshalArguments(arguments: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, args: __il::Gc<crate::System::Collections::ArrayList>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            static fn UnmarshalProperties(dict: __il::Gc<crate::System::Collections::IDictionary>, count: i32, args: __il::Gc<crate::System::Collections::ArrayList>);
            inst fn _ctor(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodMessage>) = ".ctor";
        }
    }
}
