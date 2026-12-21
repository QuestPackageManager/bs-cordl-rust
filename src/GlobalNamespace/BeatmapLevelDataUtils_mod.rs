use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelDataUtils")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelDataUtils", feature = "BeatmapLevelDataUtils")]
    class BeatmapLevelDataUtils: __il::Il2CppObject {
        consts {
            gzipByte0: u8 = 31u8;
            gzipByte1: u8 = 139u8;
        }
        methods {
            static fn CalculateAudioContentHash(audioClip: __il::Gc<crate::UnityEngine::AudioClip>) -> __il::Gc<__il::Il2CppString>;
            static fn CalculateBeatmapDataContentHash(beatmapJson: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn CalculateHashFromData(data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppString>;
            static fn CalculateHashFromPath(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn Compress(data: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn Decompress(data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetBytesFromUtf8String(data: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetUtf8String(data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppString>;
            static fn IsCompressed(data: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            static fn ReadAllTextFromData(inputData: crate::Unity::Collections::NativeArray_1_ReadOnly<u8>) -> __il::Gc<__il::Il2CppString>;
            static fn ReadAllTextFromDataAsync(inputData: crate::Unity::Collections::NativeArray_1_ReadOnly<u8>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            static fn ReadAllTextFromPath(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn ReadAllTextFromPathAsync(path: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            static fn ReadAllTextFromUrlAsync(path: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            static fn StartsWithBom(data: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
        }
    }
}
