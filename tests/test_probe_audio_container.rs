use mprobe::audio::audio_model::AudioContainer;
use std::fs::File;
use std::io::Read;


fn parse_container_from_file(path: &str) -> AudioContainer {
    let mut audio_file = File::open(path).expect(&format!("无法打开文件: {path}"));
    let mut common = [0u8; 12];
    audio_file
        .read_exact(&mut common)
        .expect(&format!("读取失败: {path}"));
    AudioContainer::detect(&common[0..4]).unwrap()
}

#[test]
fn test_parse_all_magic_headers() {
    let cases = [
        (r".\test_probe\16bit44.1kHz.flac", AudioContainer::Flac),
        (r".\test_probe\16bit44.1kHz-new.ape", AudioContainer::Ape),
        (r".\test_probe\16bit44.1kHz.tta", AudioContainer::Tta),
        (r".\test_probe\16bit44.1kHz.tak", AudioContainer::Tak),
        (r".\test_probe\dsd64.dsf", AudioContainer::Dsf),
        (r".\test_probe\dsd64.dff", AudioContainer::Dff),
        // (r".\test_probe\16bit44.1kHz.wav", AudioContainer::Wav),
    ];

    for (path, expected) in cases {
        let actual = parse_container_from_file(path);
        // 加上 path 作为报错提示，失败时一眼能看出是哪个文件出问题
        assert_eq!(actual, expected, "解析文件失败: {path}");
    }
}
