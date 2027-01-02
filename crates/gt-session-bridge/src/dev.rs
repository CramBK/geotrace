use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::protocol::TrackReference;
use crate::rfc3339;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(extend("type" = "object")))]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum DevRequest {
    GetHoverState {},
    HoverPlot(HoverPlot),
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct HoverPlot {
    /// Target to hover on the plot. Omit or pass null to clear the hover.
    #[serde(default)]
    pub target: Option<HoverPlotTarget>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum HoverPlotTarget {
    Coordinates {
        #[serde(with = "rfc3339")]
        #[cfg_attr(feature = "schema", schemars(with = "rfc3339::TimestampSchema"))]
        time: Timestamp,
        y: f64,
    },
    EmptySpace {
        #[serde(with = "rfc3339")]
        #[cfg_attr(feature = "schema", schemars(with = "rfc3339::TimestampSchema"))]
        time: Timestamp,
    },
    MetricLine {
        track: TrackReference,
        metric: String,
        #[serde(with = "rfc3339")]
        #[cfg_attr(feature = "schema", schemars(with = "rfc3339::TimestampSchema"))]
        time: Timestamp,
    },
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DevReply {
    HoverState(Box<HoverState>),
    PlotHovered,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct HoverState {
    pub plot: DevPlotHoverState,
    pub map: DevMapHoverState,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DevPlotHoverState {
    #[serde(
        default,
        serialize_with = "rfc3339::serialize_option",
        deserialize_with = "rfc3339::deserialize_option"
    )]
    pub hovered_time: Option<Timestamp>,
    pub hovered_track: Option<TrackReference>,
    pub hovered_metric_fix: Option<FixReference>,
    pub hovered_context_overlay: bool,
    pub plot_cursor_snapped: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DevMapHoverState {
    pub plot_hover_point: Option<FixReference>,
    pub plot_hover_points: Vec<FixReference>,
    pub plot_hover_snapped: bool,
    pub focused_track: Option<TrackReference>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct FixReference {
    pub track: TrackReference,
    pub point: usize,
}

#[cfg(test)]
mod tests {
    use jiff::Timestamp;
    use rstest::rstest;
    use serde_json::{Value, json};
    use uuid::Uuid;

    use super::{
        DevMapHoverState, DevPlotHoverState, DevReply, DevRequest, FixReference, HoverPlot,
        HoverPlotTarget, HoverState,
    };
    use crate::protocol::{RecordingReference, Reply, Request, TrackReference};

    #[rstest]
    #[case::get_hover_state(
        json!({ "method": "dev", "action": "get_hover_state" }),
        Request::Dev(DevRequest::GetHoverState {})
    )]
    #[case::hover_plot_clear_omitted(
        json!({ "method": "dev", "action": "hover_plot" }),
        Request::Dev(DevRequest::HoverPlot(HoverPlot { target: None }))
    )]
    #[case::hover_plot_clear_null(
        json!({ "method": "dev", "action": "hover_plot", "target": null }),
        Request::Dev(DevRequest::HoverPlot(HoverPlot { target: None }))
    )]
    #[case::hover_plot_coordinates(
        json!({
            "method": "dev",
            "action": "hover_plot",
            "target": {
                "kind": "coordinates",
                "time": SAMPLE_TIMESTAMP,
                "y": 12.5
            }
        }),
        Request::Dev(DevRequest::HoverPlot(HoverPlot {
            target: Some(HoverPlotTarget::Coordinates {
                time: SAMPLE_TIMESTAMP.parse().unwrap(),
                y: 12.5,
            }),
        }))
    )]
    #[case::hover_plot_metric_line(
        json!({
            "method": "dev",
            "action": "hover_plot",
            "target": {
                "kind": "metric_line",
                "track": SAMPLE_TRACK,
                "metric": "velocity",
                "time": SAMPLE_TIMESTAMP
            }
        }),
        Request::Dev(DevRequest::HoverPlot(HoverPlot {
            target: Some(HoverPlotTarget::MetricLine {
                track: SAMPLE_TRACK,
                metric: "velocity".to_owned(),
                time: SAMPLE_TIMESTAMP.parse().unwrap(),
            }),
        }))
    )]
    #[case::hover_plot_empty_space(
        json!({
            "method": "dev",
            "action": "hover_plot",
            "target": {
                "kind": "empty_space",
                "time": SAMPLE_TIMESTAMP
            }
        }),
        Request::Dev(DevRequest::HoverPlot(HoverPlot {
            target: Some(HoverPlotTarget::EmptySpace {
                time: SAMPLE_TIMESTAMP.parse().unwrap(),
            }),
        }))
    )]
    fn dev_requests_deserialize_and_round_trip(#[case] wire: Value, #[case] expected: Request) {
        let decoded: Request = serde_json::from_value(wire).unwrap();
        assert_eq!(decoded, expected);
        let reencoded = serde_json::to_value(&decoded).unwrap();
        assert_eq!(
            serde_json::from_value::<Request>(reencoded).unwrap(),
            expected
        );
    }

    #[rstest]
    #[case::unknown_field_on_get_hover_state(
        json!({ "method": "dev", "action": "get_hover_state", "extra": true })
    )]
    #[case::unknown_field_on_hover_plot(
        json!({ "method": "dev", "action": "hover_plot", "extra": true })
    )]
    #[case::unknown_field_on_coordinates(
        json!({
            "method": "dev",
            "action": "hover_plot",
            "target": {
                "kind": "coordinates",
                "time": "2026-02-01T14:00:00Z",
                "y": 1.0,
                "extra": 2
            }
        })
    )]
    #[case::invalid_timestamp(
        json!({
            "method": "dev",
            "action": "hover_plot",
            "target": {
                "kind": "empty_space",
                "time": "2026-02-01T14:00:00"
            }
        })
    )]
    #[case::non_numeric_y(
        json!({
            "method": "dev",
            "action": "hover_plot",
            "target": {
                "kind": "coordinates",
                "time": "2026-02-01T14:00:00Z",
                "y": "NaN"
            }
        })
    )]
    #[case::missing_metric_on_metric_line(
        json!({
            "method": "dev",
            "action": "hover_plot",
            "target": {
                "kind": "metric_line",
                "track": SAMPLE_TRACK,
                "time": "2026-02-01T14:00:00Z"
            }
        })
    )]
    fn dev_requests_reject_invalid_wire_inputs(#[case] wire: Value) {
        serde_json::from_value::<Request>(wire).unwrap_err();
    }

    #[test]
    fn dev_replies_round_trip_with_every_hover_field() {
        let time: Timestamp = SAMPLE_TIMESTAMP.parse().unwrap();
        let fix = FixReference {
            track: SAMPLE_TRACK,
            point: 7,
        };
        let other_fix = FixReference {
            track: SAMPLE_TRACK,
            point: 8,
        };
        let state = HoverState {
            plot: DevPlotHoverState {
                hovered_time: Some(time),
                hovered_track: Some(SAMPLE_TRACK),
                hovered_metric_fix: Some(fix),
                hovered_context_overlay: true,
                plot_cursor_snapped: true,
            },
            map: DevMapHoverState {
                plot_hover_point: Some(fix),
                plot_hover_points: vec![fix, other_fix],
                plot_hover_snapped: true,
                focused_track: Some(SAMPLE_TRACK),
            },
        };
        let reply = Reply::Dev(DevReply::HoverState(Box::new(state)));
        let wire = serde_json::to_value(&reply).unwrap();
        assert_eq!(wire["status"], json!("dev"));
        assert_eq!(wire["kind"], json!("hover_state"));
        assert_eq!(wire["plot"]["hovered_time"], json!(SAMPLE_TIMESTAMP));
        assert_eq!(serde_json::from_value::<Reply>(wire).unwrap(), reply);

        let hovered = Reply::Dev(DevReply::PlotHovered);
        let hovered_wire = serde_json::to_value(&hovered).unwrap();
        assert_eq!(
            hovered_wire,
            json!({ "status": "dev", "kind": "plot_hovered" })
        );
        assert_eq!(
            serde_json::from_value::<Reply>(hovered_wire).unwrap(),
            hovered
        );
    }

    #[cfg(feature = "schema")]
    #[test]
    fn dev_request_schema_emits_rfc3339_timestamps_and_target_variants() {
        let schema = serde_json::to_value(schemars::schema_for!(DevRequest)).unwrap();
        assert_eq!(schema.get("type"), Some(&json!("object")));
        let variants = schema.get("oneOf").and_then(Value::as_array).unwrap();
        assert_eq!(variants.len(), 2);
        let target = schema
            .pointer("/$defs/HoverPlotTarget/oneOf")
            .unwrap()
            .as_array()
            .unwrap();
        let kinds: Vec<_> = target
            .iter()
            .filter_map(|variant| variant.pointer("/properties/kind/const")?.as_str())
            .collect();
        assert_eq!(kinds, ["coordinates", "empty_space", "metric_line"]);
        for variant in target {
            assert_eq!(
                variant.pointer("/properties/time"),
                Some(&json!({ "type": "string", "format": "date-time" }))
            );
        }
    }

    const SAMPLE_TIMESTAMP: &str = "2026-02-01T14:00:00.250Z";
    const SAMPLE_TRACK: TrackReference = TrackReference {
        recording: RecordingReference {
            session: Uuid::from_u128(1),
            number: 2,
        },
        index: 3,
        revision: 4,
    };
}
