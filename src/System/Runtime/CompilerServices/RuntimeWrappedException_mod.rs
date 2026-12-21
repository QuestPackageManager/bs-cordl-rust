use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+RuntimeWrappedException")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "RuntimeWrappedException", feature = "System+Runtime+CompilerServices+RuntimeWrappedException")]
    class RuntimeWrappedException: crate::System::Exception {
        fields {
            pub _wrappedException: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            virtual(10) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_2();
            ctor fn New_Il2CppObject0(thrownObject: __il::Gc<__il::Il2CppObject>);
            ctor fn New_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_2() = ".ctor";
            inst fn _ctor_Il2CppObject0(thrownObject: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_WrappedException() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
