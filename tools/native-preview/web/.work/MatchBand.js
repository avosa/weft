import { defineComponent as _defineComponent } from "vue";
import { unref as _unref, createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, toDisplayString as _toDisplayString, Fragment as _Fragment } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-none)",
    width: "100%",
    height: "8px",
    flex: "none",
    background: "var(--weft-color-ink)",
    "justify-content": "center"
  }
};
const _hoisted_3 = {
  class: "weft-zstack",
  style: { "align-items": "flex-start", width: "100%", height: "40px", flex: "none" }
};
const _hoisted_4 = {
  class: "weft-hstack",
  style: {
    "align-items": "flex-start",
    gap: "var(--weft-space-none)",
    width: "100%",
    "padding-inline": "var(--weft-space-sm)",
    "padding-top": "var(--weft-space-snug)",
    "justify-content": "center"
  }
};
const _hoisted_5 = {
  key: 2,
  class: "weft-vstack",
  style: { "align-items": "flex-end", gap: "var(--weft-space-none)" }
};
const _hoisted_6 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 700, color: "var(--weft-color-onMedia)" }
};
const _hoisted_7 = {
  class: "weft-vstack",
  style: {
    gap: "var(--weft-space-fine1)",
    "padding-inline": "var(--weft-space-vast)",
    "padding-top": "var(--weft-space-fine3)"
  }
};
const _hoisted_8 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    color: "var(--weft-color-onMediaDim)",
    "--weft-line-limit": 1
  }
};
import { ref } from "vue";
import { useWeftLoop } from "./weft-width.ts";
export default _defineComponent({
  __name: "MatchBand",
  props: {
    count: { type: Number, required: false, default: 2 },
    scoreA: { type: Number, required: false, default: 0 },
    scoreB: { type: Number, required: false, default: 0 },
    scoreC: { type: Number, required: false, default: 0 },
    scoreD: { type: Number, required: false, default: 0 },
    tintA: { type: null, required: false, default: "var(--weft-color-accent)" },
    tintB: { type: null, required: false, default: "var(--weft-color-coral)" },
    tintC: { type: null, required: false, default: "var(--weft-color-lime)" },
    tintD: { type: null, required: false, default: "var(--weft-color-warning)" },
    hotA: { type: Boolean, required: false, default: false },
    hotB: { type: Boolean, required: false, default: false },
    hotC: { type: Boolean, required: false, default: false },
    hotD: { type: Boolean, required: false, default: false },
    pointsA: { type: String, required: false, default: "" },
    pointsB: { type: String, required: false, default: "" },
    lostA: { type: Boolean, required: false, default: false },
    lostB: { type: Boolean, required: false, default: false },
    many: { type: Boolean, required: false, default: false },
    homeRank: { type: String, required: false, default: "" },
    homeTint: { type: null, required: false, default: "var(--weft-color-onMedia)" },
    round: { type: String, required: false, default: "" },
    roundOf: { type: String, required: false, default: "" },
    bigCount: { type: String, required: false, default: "" },
    clock: { type: String, required: true },
    clockGround: { type: null, required: false, default: "var(--weft-color-clear)" },
    clockInk: { type: null, required: false, default: "var(--weft-color-onMedia)" },
    status: { type: String, required: false, default: "" },
    label: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    const beat = useWeftLoop("var(--weft-duration-pulse)", "over");
    const tick = useWeftLoop("var(--weft-duration-spring)", "once", 0, 0, () => !(props.bigCount.length === 0));
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-match-band weft-vstack",
        style: _normalizeStyle({
          gap: "var(--weft-space-none)",
          width: "100%",
          height: "48px",
          background: props.bigCount.length === 0 ? "var(--weft-color-ink)" : "var(--weft-color-coral)",
          "justify-content": "center"
        }),
        "aria-label": props.label
      }, [
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("div", {
            class: "weft-hstack",
            style: _normalizeStyle({
              gap: "var(--weft-space-none)",
              height: "8px",
              flex: `${props.scoreA + props.scoreB + props.scoreC + props.scoreD === 0 ? 1 : props.scoreA / (props.scoreA + props.scoreB + props.scoreC + props.scoreD)} 1 0%`,
              "min-width": "0",
              transition: "flex-grow 0.5s ease-out",
              background: props.tintA,
              opacity: props.hotA ? 0.6 + _unref(beat) * 0.4 : 1
            })
          }, [..._cache[0] || (_cache[0] = [
            _createElementVNode("div", { class: "weft-spacer" }, null, -1)
          ])], 4),
          _createElementVNode("div", {
            class: "weft-hstack",
            style: _normalizeStyle({
              gap: "var(--weft-space-none)",
              height: "8px",
              flex: `${props.scoreA + props.scoreB + props.scoreC + props.scoreD === 0 ? 1 : props.scoreB / (props.scoreA + props.scoreB + props.scoreC + props.scoreD)} 1 0%`,
              "min-width": "0",
              transition: "flex-grow 0.5s ease-out",
              background: props.tintB,
              opacity: props.hotB ? 0.6 + _unref(beat) * 0.4 : 1,
              "padding-inline-start": "var(--weft-space-hair)"
            })
          }, [..._cache[1] || (_cache[1] = [
            _createElementVNode("div", { class: "weft-spacer" }, null, -1)
          ])], 4),
          props.count > 2 ? (_openBlock(), _createElementBlock("div", {
            key: 0,
            class: "weft-hstack",
            style: _normalizeStyle({
              gap: "var(--weft-space-none)",
              height: "8px",
              flex: `${props.scoreA + props.scoreB + props.scoreC + props.scoreD === 0 ? 1 : props.scoreC / (props.scoreA + props.scoreB + props.scoreC + props.scoreD)} 1 0%`,
              "min-width": "0",
              transition: "flex-grow 0.5s ease-out",
              background: props.tintC,
              opacity: props.hotC ? 0.6 + _unref(beat) * 0.4 : 1,
              "padding-inline-start": "var(--weft-space-hair)"
            })
          }, [..._cache[2] || (_cache[2] = [
            _createElementVNode("div", { class: "weft-spacer" }, null, -1)
          ])], 4)) : _createCommentVNode("v-if", true),
          props.count > 3 ? (_openBlock(), _createElementBlock("div", {
            key: 1,
            class: "weft-hstack",
            style: _normalizeStyle({
              gap: "var(--weft-space-none)",
              height: "8px",
              flex: `${props.scoreA + props.scoreB + props.scoreC + props.scoreD === 0 ? 1 : props.scoreD / (props.scoreA + props.scoreB + props.scoreC + props.scoreD)} 1 0%`,
              "min-width": "0",
              transition: "flex-grow 0.5s ease-out",
              background: props.tintD,
              opacity: props.hotD ? 0.6 + _unref(beat) * 0.4 : 1,
              "padding-inline-start": "var(--weft-space-hair)"
            })
          }, [..._cache[3] || (_cache[3] = [
            _createElementVNode("div", { class: "weft-spacer" }, null, -1)
          ])], 4)) : _createCommentVNode("v-if", true)
        ]),
        _createElementVNode("div", _hoisted_3, [
          _createElementVNode("div", _hoisted_4, [
            props.many ? (_openBlock(), _createElementBlock("span", {
              key: 0,
              class: "weft-text",
              style: _normalizeStyle({
                font: "var(--weft-type-largeTitle)",
                "font-weight": 800,
                color: props.bigCount.length === 0 ? props.homeTint : "var(--weft-color-onMedia)",
                "font-variant-numeric": "tabular-nums"
              })
            }, _toDisplayString(props.homeRank), 5)) : (_openBlock(), _createElementBlock("span", {
              key: 1,
              class: "weft-text",
              style: _normalizeStyle({
                font: "var(--weft-type-largeTitle)",
                "font-weight": 800,
                color: props.lostA ? "var(--weft-color-onMediaMuted)" : "var(--weft-color-onMedia)",
                "font-variant-numeric": "tabular-nums"
              })
            }, _toDisplayString(props.pointsA), 5)),
            _cache[4] || (_cache[4] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
            props.many ? (_openBlock(), _createElementBlock("div", _hoisted_5, [
              _createElementVNode("span", _hoisted_6, _toDisplayString(props.round), 1),
              _createElementVNode("span", {
                class: "weft-text",
                style: _normalizeStyle({
                  font: "var(--weft-type-caption)",
                  color: props.bigCount.length === 0 ? "var(--weft-color-onMediaMuted)" : "var(--weft-color-onMedia)"
                })
              }, _toDisplayString(props.roundOf), 5)
            ])) : (_openBlock(), _createElementBlock("span", {
              key: 3,
              class: "weft-text",
              style: _normalizeStyle({
                font: "var(--weft-type-largeTitle)",
                "font-weight": 800,
                color: props.lostB ? "var(--weft-color-onMediaMuted)" : "var(--weft-color-onMedia)",
                "font-variant-numeric": "tabular-nums"
              })
            }, _toDisplayString(props.pointsB), 5))
          ]),
          _createElementVNode("div", _hoisted_7, [
            !(props.bigCount.length === 0) ? (_openBlock(), _createElementBlock("span", {
              key: 0,
              class: "weft-text",
              style: _normalizeStyle({
                font: "var(--weft-type-largeTitle)",
                "font-weight": 800,
                color: "var(--weft-color-onMedia)",
                "font-variant-numeric": "tabular-nums",
                transform: `scale(${1.35 - _unref(tick) * 0.35})`
              })
            }, _toDisplayString(props.bigCount), 5)) : (_openBlock(), _createElementBlock(_Fragment, { key: 1 }, [
              _createElementVNode("span", {
                class: "weft-text",
                style: _normalizeStyle({
                  font: "var(--weft-type-callout)",
                  "font-weight": 800,
                  color: props.clockInk,
                  "font-variant-numeric": "tabular-nums",
                  "padding-inline": "var(--weft-space-fine9)",
                  height: "19px",
                  flex: "none",
                  background: props.clockGround,
                  "border-radius": "var(--weft-radius-sm)",
                  "align-content": "center"
                })
              }, _toDisplayString(props.clock), 5),
              _createElementVNode("span", _hoisted_8, _toDisplayString(props.status), 1)
            ], 64))
          ])
        ])
      ], 12, _hoisted_1);
    };
  }
});
