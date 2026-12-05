
use crate::brain::reseau::*;
use std::io::Write;

struct Step { f: u64, act: Option<u8>, feat: Option<Vec<f32>>, ocls: u8, seg: u32 }

#[test]
#[ignore]
fn export_reseau() {
    let srcs = std::env::var("RESEAU_SRC").expect("RESEAU_SRC");
    let out = std::env::var("RESEAU_OUT").expect("RESEAU_OUT");
    std::fs::create_dir_all(&out).unwrap();

    let mut groups: std::collections::BTreeMap<(char, u32), Vec<(u32, std::path::PathBuf)>> = Default::default();
    for d in srcs.split(':') {
        let Ok(rd) = std::fs::read_dir(d) else { continue };
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            let Some(stem) = n.strip_suffix(".txt") else { continue };
            let mut c = stem.chars();
            let p = c.next().unwrap_or(' ');
            if p != 't' && p != 'd' { continue; }
            let rest: String = c.collect();
            let mut it = rest.split('_');
            let (Some(Ok(s)), Some(Ok(k))) = (it.next().map(|x| x.parse::<u32>()), it.next().map(|x| x.parse::<u32>())) else { continue };
            groups.entry((p, s)).or_default().push((k, e.path()));
        }
    }
    let mut xf = std::io::BufWriter::new(std::fs::File::create(format!("{out}/X.f32")).unwrap());
    let mut mf = std::io::BufWriter::new(std::fs::File::create(format!("{out}/meta.tsv")).unwrap());
    let mut total = 0usize;
    for ((p, sess), mut parts) in groups {
        parts.sort();
        let (mut ch, mut cpu) = (String::from("?"), -1i32);
        let mut hist = Hist::default();
        let (mut last_f, mut seg) = (0u64, 0u32);
        let mut steps: Vec<(Step, String, i32)> = Vec::new();
        let mut prev_k = 0u32;
        for (k, path) in parts {

            if prev_k != 0 && k != prev_k + 1 { last_f = 0; }
            prev_k = k;
            let Ok(txt) = std::fs::read(&path) else { continue };
            let txt = String::from_utf8_lossy(&txt);
            for l in txt.lines() {
                if l.starts_with('#') {
                    if let Some(i) = l.find("adversaire humain (") { ch = l[i + 19..].split(')').next().unwrap_or("?").to_string(); }
                    if l.contains("adversaire : CPU") { cpu = 1; ch = "cpu".into(); }
                    if l.contains("adversaire : humain") { cpu = 0; }
                    if l.contains("nouvelle partie") { last_f = 0; }
                    continue;
                }
                let Some((f, kk, oo)) = parse_line(l) else { continue };
                if f % STEP != 0 { continue; }
                let dt = f.saturating_sub(last_f);
                if last_f == 0 || dt == 0 || dt > 30 { hist = Hist::default(); seg += 1; }
                last_f = f;
                let act = hist.step(&kk, &oo, dt as u32);
                let feat = if sample_ok(&oo) { Some(features(&kk, &oo, &hist)) } else { None };
                steps.push((Step { f, act, feat, ocls: oo.cls, seg }, ch.clone(), cpu));
            }
        }

        let n = steps.len();
        for i in 0..n {
            let Some(feat) = steps[i].0.feat.as_ref() else { continue };
            let (t, sg) = (steps[i].0.f, steps[i].0.seg);
            let mut label: Option<u8> = None;
            let mut j = i + 1;
            while j < n && steps[j].0.seg == sg && steps[j].0.f <= t + H {
                if let Some(a) = steps[j].0.act { label = Some(a); break; }
                j += 1;
            }
            if label.is_none() {

                if j < n && steps[j].0.seg == sg { label = Some(0); } else { continue; }
            }
            for v in feat { xf.write_all(&v.to_le_bytes()).unwrap(); }
            writeln!(mf, "{}{}\t{}\t{}\t{}\t{}\t{}", p, sess, t, label.unwrap(), steps[i].1, steps[i].2, steps[i].0.ocls).unwrap();
            total += 1;
        }
    }
    println!("export_reseau : {} exemples de {} entrées", total, N_FEAT);
}
