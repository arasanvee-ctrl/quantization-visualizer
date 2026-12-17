use dioxus::prelude::*;
use rand::RngExt;

// ============================================================================
// YOUR EXACT RUST LOGIC (UNCHANGED)
// ============================================================================

enum Mode {
    Min,
    Max,
}

fn min_max(input_vec: &Vec<f32>, mode: Mode) -> f32 {
    match mode {
        Mode::Min => {
            let mut min: f32 = input_vec[0];
            for i in 0..input_vec.len() {
                if input_vec[i] < min {
                    min = input_vec[i];
                }
            }
            min
        }
        Mode::Max => {
            let mut max: f32 = input_vec[0];
            for i in 0..input_vec.len() {
                if input_vec[i] > max {
                    max = input_vec[i];
                }
            }
            max
        }
    }
}

fn round(input_number: f32) -> f32 {
    ((input_number * 100.0).round()) / 100.0
}

fn clamp(input_vec: &Vec<i32>, lower_bound: i32, upper_bound: i32) -> Vec<i32> {
    let mut clamped_vec: Vec<i32> = vec![];
    for i in 0..input_vec.len() {
        if input_vec[i] < lower_bound {
            clamped_vec.push(lower_bound);
        } else if input_vec[i] > upper_bound {
            clamped_vec.push(upper_bound);
        } else {
            clamped_vec.push(input_vec[i]);
        }
    }
    clamped_vec
}

fn asymmetric_quantization(input_vec: Vec<f32>, bits: i32) -> (Vec<i32>, f32, i32) {
    let alpha: f32 = min_max(&input_vec, Mode::Max);
    let beta: f32 = min_max(&input_vec, Mode::Min);
    let scale: f32 = (alpha - beta) / (2_i32.pow(bits as u32) - 1) as f32;
    let zero: i32 = -1 * ((beta / scale).round()) as i32;
    let lower_bound: i32 = 0;
    let upper_bound: i32 = 2_i32.pow(bits as u32) - 1;
    let mut quantized_vec: Vec<i32> = vec![];
    for i in 0..input_vec.len() {
        quantized_vec.push((input_vec[i] / (scale) + zero as f32).round() as i32);
    }
    (clamp(&quantized_vec, lower_bound, upper_bound), scale, zero)
}

fn asymmetric_dequantize(input_vec: &Vec<i32>, scale: f32, zero: i32) -> Vec<f32> {
    let mut dequantized_vec: Vec<f32> = vec![];
    for i in 0..input_vec.len() {
        dequantized_vec.push(((input_vec[i] - zero) as f32) * scale);
    }
    dequantized_vec
}

fn symmetric_quantization(input_vec: Vec<f32>, bits: i32) -> (Vec<i32>, f32) {
    let mut alpha: f32 = min_max(&input_vec, Mode::Max).abs();
    let min: f32 = min_max(&input_vec, Mode::Min).abs();
    if min > alpha {
        alpha = min;
    }
    let scale: f32 = alpha / (2_i32.pow((bits - 1) as u32) - 1) as f32;
    let lower_bound: i32 = -2_i32.pow((bits - 1) as u32);
    let upper_bound: i32 = (2_i32.pow((bits - 1) as u32) - 1);
    let mut quantized_vec: Vec<i32> = vec![];
    for i in 0..input_vec.len() {
        quantized_vec.push((input_vec[i] / (scale)).round() as i32);
    }
    (clamp(&quantized_vec, lower_bound, upper_bound), scale)
}

fn symmetric_dequantize(input_vec: &Vec<i32>, scale: f32) -> Vec<f32> {
    let mut dequantized_vec: Vec<f32> = vec![];
    for i in 0..input_vec.len() {
        dequantized_vec.push(input_vec[i] as f32 * scale);
    }
    dequantized_vec
}

fn quantization_error(weights: Vec<f32>, dequantized_weights: Vec<f32>) -> f32 {
    let mut diff: f32 = 0.0;
    for i in 0..weights.len() {
        diff += (weights[i] - dequantized_weights[i]).powi(2);
    }
    diff / weights.len() as f32
}

// ============================================================================
// DIOXUS FRONTEND & DOTTED LINE ANIMATION
// ============================================================================

fn generate_weights() -> Vec<f32> {
    let mut rng = rand::rng();
    let mut weights: Vec<f32> = vec![];
    for i in 0..20 {
        let random_number = rng.random_range(-50.0..150.0);
        weights.insert(i, round(random_number));
    }
    weights[0] = min_max(&weights, Mode::Max) + 1.0;
    weights[1] = min_max(&weights, Mode::Min) - 1.0;
    weights[2] = 0.0;
    weights
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut weights = use_signal(generate_weights);
    let mut is_symmetric = use_signal(|| false);
    let mut bits = use_signal(|| 8_i32);
    let mut is_playing = use_signal(|| false);
    let mut hovered_idx = use_signal(|| None::<usize>);

    let current_weights = weights();
    let current_bits = bits();
    let symmetric_mode = is_symmetric();
    let playing = is_playing();

    let (quantized, scale, zero_opt, dequantized, mse_error) = if symmetric_mode {
        let (q, s) = symmetric_quantization(current_weights.clone(), current_bits);
        let dq = symmetric_dequantize(&q, s);
        let err = quantization_error(current_weights.clone(), dq.clone());
        (q, s, None, dq, err)
    } else {
        let (q, s, z) = asymmetric_quantization(current_weights.clone(), current_bits);
        let dq = asymmetric_dequantize(&q, s, z);
        let err = quantization_error(current_weights.clone(), dq.clone());
        (q, s, Some(z), dq, err)
    };

    let w_min = min_max(&current_weights, Mode::Min);
    let w_max = min_max(&current_weights, Mode::Max);

    let svg_width = 960.0_f32;
    let svg_height = 410.0_f32;
    let pad_x = 70.0_f32;
    let usable_w = svg_width - pad_x * 2.0;

    let (f32_domain_min, f32_domain_max) = if symmetric_mode {
        let abs_max = w_max.abs().max(w_min.abs()).max(1.0);
        (-abs_max, abs_max)
    } else {
        (w_min, w_max)
    };

    let q_domain_min = if symmetric_mode {
        -2_i32.pow((current_bits - 1) as u32) as f32
    } else {
        0.0
    };
    let q_domain_max = if symmetric_mode {
        (2_i32.pow((current_bits - 1) as u32) - 1) as f32
    } else {
        (2_i32.pow(current_bits as u32) - 1) as f32
    };

    let map_f32_x = |val: f32| -> f32 {
        let span = (f32_domain_max - f32_domain_min).max(0.0001);
        pad_x + ((val - f32_domain_min) / span) * usable_w
    };

    let map_q_x = |val: i32| -> f32 {
        let span = (q_domain_max - q_domain_min).max(1.0);
        pad_x + ((val as f32 - q_domain_min) / span) * usable_w
    };

    let y_f32 = 85.0_f32;
    let y_quant = 215.0_f32;
    let y_dequant = 345.0_f32;

    let anim_class = if playing {
        "dotted-flow playing"
    } else {
        "dotted-flow paused"
    };

    rsx! {
        style {
            r#"
            * {{ box-sizing: border-box; font-family: system-ui, -apple-system, sans-serif; }}
            body {{ margin: 0; background: #0f172a; color: #f8fafc; }}
            .container {{ max-width: 1080px; margin: 0 auto; padding: 24px; }}
            .header {{ display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 16px; margin-bottom: 20px; }}
            .title {{ margin: 0; font-size: 1.5rem; font-weight: 700; color: #38bdf8; }}
            .controls {{ display: flex; flex-wrap: wrap; gap: 10px; align-items: center; background: #1e293b; padding: 14px 18px; border-radius: 12px; border: 1px solid #334155; margin-bottom: 20px; }}
            button {{ cursor: pointer; border: none; border-radius: 8px; padding: 9px 16px; font-weight: 600; font-size: 0.9rem; transition: 0.15s ease; }}
            .btn-play {{ background: #10b981; color: #06281e; }}
            .btn-play.active {{ background: #f59e0b; color: #271702; }}
            .btn-mode {{ background: #334155; color: #e2e8f0; }}
            .btn-mode.selected {{ background: #38bdf8; color: #082f49; }}
            .btn-regen {{ background: #6366f1; color: #ffffff; }}
            .metrics {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(170px, 1fr)); gap: 12px; margin-bottom: 20px; }}
            .card {{ background: #1e293b; border: 1px solid #334155; border-radius: 10px; padding: 12px 16px; }}
            .card-label {{ font-size: 0.78rem; color: #94a3b8; text-transform: uppercase; letter-spacing: 0.05em; }}
            .card-val {{ font-size: 1.25rem; font-weight: 700; margin-top: 4px; color: #f1f5f9; }}
            .svg-box {{ background: #1e293b; border: 1px solid #334155; border-radius: 12px; padding: 12px; overflow-x: auto; }}
            .dotted-flow {{
                stroke-dasharray: 6 6;
                stroke-dashoffset: 0;
                animation: dashMove 1.1s linear infinite;
            }}
            .dotted-flow.paused {{
                animation-play-state: paused;
            }}
            .dotted-flow.playing {{
                animation-play-state: running;
            }}
            @keyframes dashMove {{
                to {{
                    stroke-dashoffset: -24;
                }}
            }}
            table {{ width: 100%; border-collapse: collapse; margin-top: 20px; background: #1e293b; border-radius: 10px; overflow: hidden; font-size: 0.88rem; }}
            th, td {{ padding: 9px 12px; text-align: right; border-bottom: 1px solid #334155; }}
            th {{ background: #0f172a; color: #94a3b8; font-weight: 600; }}
            tr:hover {{ background: #273549; }}
            "#
        }

        div { class: "container",
            div { class: "header",
                h1 { class: "title", "Quantization Visualizer (Symmetric vs Asymmetric)" }
                button {
                    class: "btn-regen",
                    onclick: move |_| weights.set(generate_weights()),
                    "Regenerate 20 Weights"
                }
            }

            div { class: "controls",
                button {
                    class: if playing { "btn-play active" } else { "btn-play" },
                    onclick: move |_| is_playing.set(!playing),
                    if playing { "Pause Animation" } else { "Play Animation" }
                }

                button {
                    class: if !symmetric_mode { "btn-mode selected" } else { "btn-mode" },
                    onclick: move |_| is_symmetric.set(false),
                    "Asymmetric"
                }

                button {
                    class: if symmetric_mode { "btn-mode selected" } else { "btn-mode" },
                    onclick: move |_| is_symmetric.set(true),
                    "Symmetric"
                }

                div { style: "margin-left: auto; display: flex; align-items: center; gap: 8px;",
                    label { "Bit-width ({current_bits}-bit):" }
                    input {
                        r#type: "range",
                        min: "2",
                        max: "8",
                        value: "{current_bits}",
                        oninput: move |evt| {
                            if let Ok(val) = evt.value().parse::<i32>() {
                                bits.set(val);
                            }
                        }
                    }
                }
            }

            div { class: "metrics",
                div { class: "card",
                    div { class: "card-label", "Mode" }
                    div { class: "card-val", if symmetric_mode { "Symmetric" } else { "Asymmetric" } }
                }
                div { class: "card",
                    div { class: "card-label", "Scale (S)" }
                    div { class: "card-val", "{scale:.4}" }
                }
                div { class: "card",
                    div { class: "card-label", "Zero-Point (Z)" }
                    div {
                        class: "card-val",
                        match zero_opt {
                            Some(z) => format!("{z}"),
                            None => "0 (None)".to_string(),
                        }
                    }
                }
                div { class: "card",
                    div { class: "card-label", "Quantization Error (MSE)" }
                    div { class: "card-val", style: "color: #f43f5e;", "{mse_error:.5}" }
                }
            }


                  div { class: "svg-box",
                svg {
                    width: "{svg_width}",
                    height: "{svg_height}",
                    view_box: "0 0 {svg_width} {svg_height}",

                    text { x: "{pad_x}", y: "{y_f32 - 32.0}", fill: "#38bdf8", font_size: "13", font_weight: "bold",
                        "1. Original F32 Weights [{f32_domain_min:.2} .. {f32_domain_max:.2}]"
                    }
                    line { x1: "{pad_x}", y1: "{y_f32}", x2: "{svg_width - pad_x}", y2: "{y_f32}", stroke: "#475569", stroke_width: "3" }

                    text { x: "{pad_x}", y: "{y_quant - 24.0}", fill: "#10b981", font_size: "13", font_weight: "bold",
                        "2. Quantized Int{current_bits} Grid [{q_domain_min as i32} .. {q_domain_max as i32}]"
                    }
                    line { x1: "{pad_x}", y1: "{y_quant}", x2: "{svg_width - pad_x}", y2: "{y_quant}", stroke: "#475569", stroke_width: "3" }

                    text { x: "{pad_x}", y: "{y_dequant - 24.0}", fill: "#f59e0b", font_size: "13", font_weight: "bold",
                        "3. Dequantized F32 Weights (Error = Original - Dequantized)"
                    }
                    line { x1: "{pad_x}", y1: "{y_dequant}", x2: "{svg_width - pad_x}", y2: "{y_dequant}", stroke: "#475569", stroke_width: "3" }

                    {
                        let zero_f32_x = map_f32_x(0.0);
                        let zero_q_x = map_q_x(zero_opt.unwrap_or(0));
                        rsx! {
                            line { x1: "{zero_f32_x}", y1: "{y_f32 - 12.0}", x2: "{zero_f32_x}", y2: "{y_f32 + 12.0}", stroke: "#f43f5e", stroke_width: "2" }
                            text { x: "{zero_f32_x - 14.0}", y: "{y_f32 - 16.0}", fill: "#f43f5e", font_size: "11", "0.0" }

                            line { x1: "{zero_q_x}", y1: "{y_quant - 12.0}", x2: "{zero_q_x}", y2: "{y_quant + 12.0}", stroke: "#f43f5e", stroke_width: "2" }
                            text {
                                x: "{zero_q_x - 18.0}",
                                y: "{y_quant - 16.0}",
                                fill: "#f43f5e",
                                font_size: "11",
                                if let Some(z) = zero_opt { "Z={z}" } else { "0" }
                            }
                        }
                    }

                    for i in 0..current_weights.len() {
                        {
                            let w = current_weights[i];
                            let q = quantized[i];
                            let dq = dequantized[i];

                            let x1 = map_f32_x(w);
                            let x2 = map_q_x(q);
                            let x3 = map_f32_x(dq);

                            let is_hovered = hovered_idx() == Some(i);
                            let opacity = if hovered_idx().is_none() || is_hovered { "0.95" } else { "0.2" };
                            let stroke_w = if is_hovered { "2.8" } else { "1.6" };

                            rsx! {
                                g {
                                    key: "{i}",
                                    opacity: "{opacity}",
                                    onmouseenter: move |_| hovered_idx.set(Some(i)),
                                    onmouseleave: move |_| hovered_idx.set(None),

                                    line {
                                        class: "{anim_class}",
                                        x1: "{x1}",
                                        y1: "{y_f32}",
                                        x2: "{x2}",
                                        y2: "{y_quant}",
                                        stroke: "#38bdf8",
                                        stroke_width: "{stroke_w}",
                                    }

                                    line {
                                        class: "{anim_class}",
                                        x1: "{x2}",
                                        y1: "{y_quant}",
                                        x2: "{x3}",
                                        y2: "{y_dequant}",
                                        stroke: "#f59e0b",
                                        stroke_width: "{stroke_w}",
                                    }

                                    circle { cx: "{x1}", cy: "{y_f32}", r: "5", fill: "#38bdf8" }
                                    circle { cx: "{x2}", cy: "{y_quant}", r: "5", fill: "#10b981" }
                                    circle { cx: "{x3}", cy: "{y_dequant}", r: "5", fill: "#f59e0b" }

                                    if is_hovered {
                                        text { x: "{x1}", y: "{y_f32 - 12.0}", fill: "#ffffff", font_size: "11", text_anchor: "middle",
                                            "w[{i}]={w:.2}"
                                        }
                                        text { x: "{x2}", y: "{y_quant - 12.0}", fill: "#10b981", font_size: "11", text_anchor: "middle",
                                            "q={q}"
                                        }
                                        text { x: "{x3}", y: "{y_dequant + 20.0}", fill: "#f59e0b", font_size: "11", text_anchor: "middle",
                                            "dq={dq:.2} (err={(w - dq).abs():.2})"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            table {
                thead {
                    tr {
                        th { style: "text-align: left;", "Index" }
                        th { "Original F32" }
                        th { "Quantized (i32)" }
                        th { "Dequantized F32" }
                        th { "Squared Error" }
                    }
                }
                tbody {
                    for i in 0..current_weights.len() {
                        {
                            let w = current_weights[i];
                            let q = quantized[i];
                            let dq = dequantized[i];
                            let sq_err = (w - dq).powi(2);
                            rsx! {
                                tr {
                                    onmouseenter: move |_| hovered_idx.set(Some(i)),
                                    onmouseleave: move |_| hovered_idx.set(None),
                                    td { style: "text-align: left; color: #94a3b8;", "w[{i}]" }
                                    td { style: "color: #38bdf8;", "{w:.2}" }
                                    td { style: "color: #10b981;", "{q}" }
                                    td { style: "color: #f59e0b;", "{dq:.4}" }
                                    td { style: "color: #f43f5e;", "{sq_err:.5}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
