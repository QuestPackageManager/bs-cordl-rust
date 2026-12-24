use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+FixedAttachmentArray_1"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.NativeRenderPassCompiler", "FixedAttachmentArray`1", feature = "UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+FixedAttachmentArray_1")]
    struct FixedAttachmentArray_1<DataType> {
        fields {
            pub a0: DataType,
            pub a1: DataType,
            pub a2: DataType,
            pub a3: DataType,
            pub a4: DataType,
            pub a5: DataType,
            pub a6: DataType,
            pub a7: DataType,
            pub activeAttachments: i32,
        }
        consts {
            MaxAttachments: i32 = 8i32;
        }
        methods {
            inst fn Add(data: __il::ByRef<DataType>) -> i32;
            inst fn Clear();
            inst fn _ctor_Il2CppArray1(attachments: __il::Gc<__il::Il2CppArray<DataType>>) = ".ctor";
            inst fn _ctor_NativeArray_1_2(attachments: crate::Unity::Collections::NativeArray_1<DataType>) = ".ctor";
            inst fn _ctor_i32_0(numAttachments: i32) = ".ctor";
            inst fn get_Item(index: i32) -> DataType as __il::ByRefMut<DataType>;
            inst fn get_size() -> i32;
        }
    }
}
