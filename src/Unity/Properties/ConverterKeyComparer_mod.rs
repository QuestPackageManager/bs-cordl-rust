use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+ConverterKeyComparer")]
cordl_type! {
    #[il2cpp("Unity.Properties", "ConverterKeyComparer", feature = "Unity+Properties+ConverterKeyComparer")]
    class ConverterKeyComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEqualityComparer_1<crate::Unity::Properties::ConverterKey>,
        }
        methods {
            inst fn Equals(x: crate::Unity::Properties::ConverterKey, y: crate::Unity::Properties::ConverterKey) -> bool;
            inst fn GetHashCode(obj: crate::Unity::Properties::ConverterKey) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
