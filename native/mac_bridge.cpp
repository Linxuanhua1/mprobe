#include <cstdint>
#include <cstring>
#include <memory>

#include "All.h"
#include "MACLib.h"
#include "CharacterHelper.h"

extern "C"
{

    struct ApeInfoC
    {
        // 1. 编码器与版本信息
        std::int64_t file_version;
        std::int64_t program_version;
        std::int64_t compression_level;
        std::int64_t format_flags;

        // 2. 音频基础采样参数
        std::int64_t sample_rate;
        std::int64_t channels;
        std::int64_t bits_per_sample;
        std::int64_t bytes_per_sample;
        std::int64_t block_align;

        // 3. 帧与采样块（Block）结构
        std::int64_t blocks_per_frame;
        std::int64_t final_frame_blocks;
        std::int64_t total_frames;
        std::int64_t total_blocks;

        // 4. 文件与数据字节大小
        std::int64_t ape_total_bytes;
        std::int64_t wav_header_bytes;
        std::int64_t wav_data_bytes;
        std::int64_t wav_terminating_bytes;
        std::int64_t wav_total_bytes;

    };

    std::int32_t read_ape_info_utf8(const char *filename_utf8, ApeInfoC *out)
    {
        if ((filename_utf8 == nullptr) || (out == nullptr))
        {
            return 5000;
        }

        std::memset(out, 0, sizeof(ApeInfoC));

        APE::CSmartPtr<APE::str_utfn> filename(
            APE::CAPECharacterHelper::GetUTFNFromUTF8(
                reinterpret_cast<const APE::str_utf8 *>(filename_utf8)),
            true);

        if (filename.GetPtr() == nullptr)
        {
            return 5000;
        }

        int error_code = APE_ERROR_UNDEFINED;

        std::unique_ptr<APE::IAPEDecompress> decoder(
            ::CreateIAPEDecompress(
                filename.GetPtr(),
                &error_code,
                true,
                false,
                false));

        if (!decoder)
        {
            return error_code == 0 ? -1 : error_code;
        }

        auto get = [&decoder](APE::IAPEDecompress::APE_INFO_FIELDS field)
        {
            return static_cast<std::int64_t>(decoder->GetInfo(field));
        };

        out->file_version = get(APE::IAPEDecompress::APE_INFO_FILE_VERSION);
        out->program_version = get(APE::IAPEDecompress::APE_INFO_PROGRAM_VERSION);
        out->compression_level = get(APE::IAPEDecompress::APE_INFO_COMPRESSION_LEVEL);
        out->format_flags = get(APE::IAPEDecompress::APE_INFO_FORMAT_FLAGS);

        out->sample_rate = get(APE::IAPEDecompress::APE_INFO_SAMPLE_RATE);
        out->channels = get(APE::IAPEDecompress::APE_INFO_CHANNELS);
        out->bits_per_sample = get(APE::IAPEDecompress::APE_INFO_BITS_PER_SAMPLE);
        out->bytes_per_sample = get(APE::IAPEDecompress::APE_INFO_BYTES_PER_SAMPLE);
        out->block_align = get(APE::IAPEDecompress::APE_INFO_BLOCK_ALIGN);

        out->blocks_per_frame = get(APE::IAPEDecompress::APE_INFO_BLOCKS_PER_FRAME);
        out->final_frame_blocks = get(APE::IAPEDecompress::APE_INFO_FINAL_FRAME_BLOCKS);
        out->total_frames = get(APE::IAPEDecompress::APE_INFO_TOTAL_FRAMES);
        out->total_blocks = get(APE::IAPEDecompress::APE_INFO_TOTAL_BLOCKS);

        out->ape_total_bytes = get(APE::IAPEDecompress::APE_INFO_APE_TOTAL_BYTES);
        out->wav_header_bytes = get(APE::IAPEDecompress::APE_INFO_WAV_HEADER_BYTES);
        out->wav_data_bytes = get(APE::IAPEDecompress::APE_INFO_WAV_DATA_BYTES);
        out->wav_terminating_bytes = get(APE::IAPEDecompress::APE_INFO_WAV_TERMINATING_BYTES);
        out->wav_total_bytes = get(APE::IAPEDecompress::APE_INFO_WAV_TOTAL_BYTES);
        
        return 0;
    };
}