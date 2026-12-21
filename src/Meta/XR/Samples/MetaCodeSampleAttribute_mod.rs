use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+Samples+MetaCodeSampleAttribute")]
cordl_type! {
    #[il2cpp("Meta.XR.Samples", "MetaCodeSampleAttribute", feature = "Meta+XR+Samples+MetaCodeSampleAttribute")]
    class MetaCodeSampleAttribute: crate::System::Attribute {
        fields {
            pub _SampleName_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(sampleName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(sampleName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_SampleName() -> __il::Gc<__il::Il2CppString>;
            inst fn set_SampleName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
