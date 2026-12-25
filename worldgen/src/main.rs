use clap::Parser;
use docta_worldgen::corpus::Options;
use docta_worldgen::dataset::{Config, write};
use docta_worldgen::split::Ratios;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Generates fictional worlds, their sources and questions as JSONL v5.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// Global seed; every world seed derives from it.
    #[arg(long, default_value_t = 42)]
    seed: u64,
    /// Number of worlds to generate.
    #[arg(long, default_value_t = 1000)]
    worlds: u64,
    /// Output directory for train.jsonl, val.jsonl, test.jsonl and ood.jsonl.
    #[arg(long, default_value = "data")]
    out: PathBuf,
    /// Share of worlds per split, as train,val,test,ood.
    #[arg(long, default_value = "0.7,0.1,0.1,0.1", value_parser = Ratios::parse)]
    split_ratio: Ratios,
    /// Share of questions per world that no source can answer.
    #[arg(long, default_value_t = 0.33, value_parser = parse_ratio)]
    unanswerable_ratio: f64,
    /// Maximum reasoning hops per question.
    #[arg(long, default_value_t = 2, value_parser = clap::value_parser!(u8).range(1..=2))]
    max_hops: u8,
    /// Ceiling on the share of answerable retrieve questions whose fact gets
    /// a trap (contradiction, false consensus or undecidable): one trap per
    /// true source and none on a fact another question uses, so fewer get one
    /// (about 23% at 0.3). The real count is reported per split.
    #[arg(long, default_value_t = 0.3, value_parser = parse_ratio)]
    trap_ratio: f64,
    /// Share of sentences naming a second entity they state nothing about;
    /// 0 writes none and leaves every other draw of the worlds as it is.
    #[arg(long, default_value_t = docta_worldgen::mentions::RATE, value_parser = parse_ratio)]
    mention_rate: f64,
    /// Share of seen sentences written in a frame shared by several
    /// predicates; 0 writes none and leaves every other draw as it is.
    #[arg(long, default_value_t = docta_worldgen::shared_frames::WEIGHT, value_parser = parse_ratio)]
    frame_weight: f64,
    /// Share of the seen sentences no frame took written in a common form
    /// (possessive, "there is", reported forms); 0, the default, writes none
    /// and leaves every other draw as it is.
    #[arg(long, default_value_t = 0.0, value_parser = parse_ratio)]
    common_weight: f64,
    /// Share of the seen sentences of true sources opened by an opener
    /// ("Still,", "In several accounts,"); 0, the default, writes none.
    #[arg(long, default_value_t = 0.0, value_parser = parse_ratio)]
    opener_weight: f64,
    /// Share of the seen sentences giving a number that hedge it ("about
    /// 1432", "roughly 5210"); 0, the default, writes none.
    #[arg(long, default_value_t = 0.0, value_parser = parse_ratio)]
    hedge_weight: f64,
    /// Share of the pairs of adjacent seen sentences of true sources joined
    /// into one ("..., and ...", "..., while ..."); 0, the default, writes none.
    #[arg(long, default_value_t = 0.0, value_parser = parse_ratio)]
    joined_weight: f64,
    /// Share of the sentences no frame or common form took written in a
    /// verbal form ("may be given as", "can be listed as"); val and ood
    /// write their own held-out ones. 0, the default, writes none.
    #[arg(long, default_value_t = 0.0, value_parser = parse_ratio)]
    verbal_weight: f64,
    /// Share of the sentences no frame, common form or verbal form took
    /// written in one of ten added clauses of their relation ("is housed
    /// in", "is part of"); val and ood write one of their own. 0, the
    /// default, writes none.
    #[arg(long, default_value_t = 0.0, value_parser = parse_ratio)]
    clause_weight: f64,
    /// Share of the sentences giving a year after "in", "since" or "to" that
    /// write it as a date ("on December 9, 1966"); val and ood write forms
    /// of their own. 0, the default, writes none.
    #[arg(long, default_value_t = 0.0, value_parser = parse_ratio)]
    date_weight: f64,
    /// Share of train's and test's questions about a city asked with "What
    /// is the ... of", so "What" does not always ask a number. 0, the
    /// default, asks none.
    #[arg(long, default_value_t = 0.0, value_parser = parse_ratio)]
    what_weight: f64,
    /// Share of train's and test's questions about a year written in a date
    /// that ask its day or its month instead, so a date's numbers are told
    /// apart. 0, the default, asks none.
    #[arg(long, default_value_t = 0.0, value_parser = parse_ratio)]
    date_part_weight: f64,
    /// Share of train's and test's one-hop and two-hop questions asked in
    /// one of three more wordings of their predicate ("When was {s}
    /// founded?"), so a predicate is not known by three sentences. 0, the
    /// default, asks none.
    #[arg(long, default_value_t = 0.0, value_parser = parse_ratio)]
    question_weight: f64,
    /// Share of train's and test's questions asking a name that are asked
    /// as a lead and their predicate's noun ("You know the guild of
    /// {s}?"), a question asking a number a quarter as often, so no lead
    /// goes with one kind of answer. 0, the default, asks none.
    #[arg(long, default_value_t = 0.0, value_parser = parse_ratio)]
    noun_weight: f64,
    /// Share of train's and test's comparisons asked in one of three more
    /// wordings of their predicate ("One lies higher, {s} or {o}: which?"),
    /// so a comparison is not known by three sentences. 0, the default,
    /// asks none.
    #[arg(long, default_value_t = 0.0, value_parser = parse_ratio)]
    comparison_weight: f64,
    /// Share of train's and test's questions said in a form: a lead before
    /// the question ("I wonder: "), a close after it (", please?"), or both,
    /// so a question is not known by its first and last words. 0, the
    /// default, writes none.
    #[arg(long, default_value_t = 0.0, value_parser = parse_ratio)]
    question_form_weight: f64,
    /// Share of the links of a world (where a guild is based, where a
    /// person lives, which guild they belong to) for which the world also
    /// holds a negated fact: another entity the subject is *not* linked to,
    /// which a source may state ("... is not a member of ...") and a
    /// question ask, in place of that share of the one-hop questions. The
    /// Python readers do not know a negated fact yet: above 0 is for the
    /// generator's own tests (docs/design-negation.md). 0, the default,
    /// holds none.
    #[arg(long, default_value_t = 0.0, value_parser = parse_ratio)]
    negation_weight: f64,
    /// Write the seen phrasings the orchestrator's rules read to this file,
    /// then stop.
    #[arg(long)]
    emit_templates: Option<PathBuf>,
    /// Write `--names` invented names drawn from `--seed`, one per line, to
    /// this file, then stop: the delexicalised corpus takes its names here.
    #[arg(long)]
    emit_names: Option<PathBuf>,
    /// How many names `--emit-names` writes.
    #[arg(long, default_value_t = 200_000)]
    names: usize,
}

fn parse_ratio(text: &str) -> Result<f64, String> {
    let r: f64 = text.parse().map_err(|e| format!("{e}"))?;
    if (0.0..=1.0).contains(&r) {
        Ok(r)
    } else {
        Err("must be within [0, 1]".into())
    }
}

/// Writes a side file instead of worlds.
fn emit(path: &Path, text: &str) -> ExitCode {
    match std::fs::write(path, text) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    let args = Args::parse();
    if let Some(path) = &args.emit_templates {
        return emit(path, &docta_worldgen::export::seen_templates_json());
    }
    if let Some(path) = &args.emit_names {
        let mut text = docta_worldgen::pool::pool(args.seed, args.names).join("\n");
        text.push('\n');
        return emit(path, &text);
    }
    let cfg = Config {
        seed: args.seed,
        worlds: args.worlds,
        ratios: args.split_ratio,
        options: Options {
            unanswerable_ratio: args.unanswerable_ratio,
            max_hops: args.max_hops,
            trap_ratio: args.trap_ratio,
            mention_rate: args.mention_rate,
            frame_weight: args.frame_weight,
            common_weight: args.common_weight,
            opener_weight: args.opener_weight,
            hedge_weight: args.hedge_weight,
            joined_weight: args.joined_weight,
            verbal_weight: args.verbal_weight,
            clause_weight: args.clause_weight,
            date_weight: args.date_weight,
            what_weight: args.what_weight,
            part_weight: args.date_part_weight,
            question_weight: args.question_weight,
            noun_weight: args.noun_weight,
            comparison_weight: args.comparison_weight,
            form_weight: args.question_form_weight,
            negation_weight: args.negation_weight,
        },
    };
    match write(&cfg, &args.out) {
        Ok(counts) => {
            for (split, c) in counts {
                eprintln!(
                    "{}: {} worlds, {} questions, {} with a trap",
                    split.as_str(),
                    c.worlds,
                    c.questions,
                    c.traps
                );
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
