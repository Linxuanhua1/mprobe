use std::env;
use std::process::ExitCode;

use mprobe::audio::{probe_audio_stream};
use mprobe::audio::error::ParseError;


fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() {
        eprintln!("{}", ParseError::MissingArgument);
        return ExitCode::FAILURE
    }

    let file_path = &args[0];
    // 先不考虑是否跳过id3的问题，仅处理无元数据的情况，根据各个格式的魔术头判断格式

    let audio_stream_info = probe_audio_stream(file_path).unwrap();

    println!("{:#?}", audio_stream_info);

    ExitCode::SUCCESS
}

