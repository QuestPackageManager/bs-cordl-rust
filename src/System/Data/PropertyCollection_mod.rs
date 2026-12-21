use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+PropertyCollection")]
cordl_type! {
    #[il2cpp("System.Data", "PropertyCollection", feature = "System+Data+PropertyCollection")]
    class PropertyCollection: crate::System::Collections::Hashtable {
        implements {
            crate::System::ICloneable,
        }
        methods {
            virtual(25) fn Clone() -> __il::Gc<__il::Il2CppObject>;
            ctor fn New_0();
            ctor fn New_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
