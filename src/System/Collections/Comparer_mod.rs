use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Comparer")]
cordl_type! {
    #[il2cpp("System.Collections", "Comparer", feature = "System+Collections+Comparer")]
    class Comparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::IComparer,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _compareInfo: __il::Gc<crate::System::Globalization::CompareInfo>,
        }
        methods {
            inst fn Compare(a: __il::Gc<__il::Il2CppObject>, b: __il::Gc<__il::Il2CppObject>) -> i32;
            inst fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_CultureInfo0(culture: __il::Gc<crate::System::Globalization::CultureInfo>);
            ctor fn New_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_CultureInfo0(culture: __il::Gc<crate::System::Globalization::CultureInfo>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
