import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-text",
  style: { font: "var(--weft-type-title)", "font-weight": 700, color: "var(--weft-color-onMedia)" },
  role: "heading",
  "aria-level": "2"
};
const _hoisted_3 = {
  class: "weft-text",
  style: { font: "var(--weft-type-footnote)", color: "var(--weft-color-onMediaFaint)" }
};
const _hoisted_4 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-sm)", width: "100%", "justify-content": "center" }
};
const _hoisted_5 = {
  class: "weft-vstack",
  style: { gap: "var(--weft-space-none)", flex: "1 1 0%", "min-width": "0" }
};
const _hoisted_6 = {
  class: "weft-text",
  style: { font: "var(--weft-type-largeTitle)", "font-weight": 700, color: "var(--weft-color-accent)" }
};
const _hoisted_7 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    color: "var(--weft-color-onMediaMuted)",
    "--weft-line-limit": 1
  }
};
const _hoisted_8 = {
  class: "weft-vstack",
  style: { gap: "var(--weft-space-none)", flex: "1 1 0%", "min-width": "0" }
};
const _hoisted_9 = {
  class: "weft-text",
  style: { font: "var(--weft-type-largeTitle)", "font-weight": 700, color: "var(--weft-color-coral)" }
};
const _hoisted_10 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    color: "var(--weft-color-onMediaMuted)",
    "--weft-line-limit": 1
  }
};
const _hoisted_11 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xs)", width: "100%", "justify-content": "center" }
};
const _hoisted_12 = ["aria-label"];
const _hoisted_13 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 700,
    color: "var(--weft-color-onAccent)",
    "--weft-line-limit": 1,
    "padding-inline": "var(--weft-space-md)",
    width: "100%",
    height: "44px",
    background: "var(--weft-color-accent)",
    "border-radius": "var(--weft-radius-pill)",
    "text-align": "center",
    "align-content": "center"
  }
};
const _hoisted_14 = ["aria-label"];
const _hoisted_15 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 600,
    color: "var(--weft-color-onMedia)",
    "--weft-line-limit": 1,
    "padding-inline": "var(--weft-space-md)",
    width: "100%",
    height: "44px",
    background: "var(--weft-color-onMediaPane)",
    "border-radius": "var(--weft-radius-pill)",
    "text-align": "center",
    "align-content": "center"
  }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "MatchResultCard",
  props: {
    headline: { type: String, required: true },
    detail: { type: String, required: true },
    pointsA: { type: String, required: true },
    pointsB: { type: String, required: true },
    nameA: { type: String, required: true },
    nameB: { type: String, required: true },
    winner: { type: String, required: false, default: "" },
    firstLabel: { type: String, required: true },
    secondLabel: { type: String, required: false, default: "" },
    label: { type: String, required: true }
  },
  emits: ["first", "second"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-match-result-card weft-vstack",
        style: {
          gap: "var(--weft-space-md)",
          padding: "var(--weft-space-md)",
          width: "100%",
          "max-width": "340px",
          background: "var(--weft-color-ink)",
          "border-radius": "var(--weft-radius-xl)",
          border: "1px solid var(--weft-color-onMediaHairline)"
        },
        "aria-label": props.label,
        role: "group"
      }, [
        _createElementVNode("div", {
          class: "weft-vstack",
          style: _normalizeStyle({
            gap: "var(--weft-space-xxs)",
            "padding-block": "var(--weft-space-md)",
            width: "100%",
            background: props.winner === "a" ? "var(--weft-color-accent)" : props.winner === "b" ? "var(--weft-color-coral)" : "var(--weft-color-inkMuted)",
            "border-radius": "var(--weft-radius-lg)"
          })
        }, [
          _createVNode(Icon, {
            name: "crown",
            tint: "var(--weft-color-onMedia)",
            size: 22
          }),
          _createElementVNode("span", _hoisted_2, _toDisplayString(props.headline), 1),
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.detail), 1)
        ], 4),
        _createElementVNode("div", _hoisted_4, [
          _createElementVNode("div", _hoisted_5, [
            _createElementVNode("span", _hoisted_6, _toDisplayString(props.pointsA), 1),
            _createElementVNode("span", _hoisted_7, _toDisplayString(props.nameA), 1)
          ]),
          _cache[2] || (_cache[2] = _createElementVNode("span", {
            class: "weft-text",
            style: { font: "var(--weft-type-title)", color: "var(--weft-color-onMediaMuted)" }
          }, " – ", -1)),
          _createElementVNode("div", _hoisted_8, [
            _createElementVNode("span", _hoisted_9, _toDisplayString(props.pointsB), 1),
            _createElementVNode("span", _hoisted_10, _toDisplayString(props.nameB), 1)
          ])
        ]),
        _createElementVNode("div", _hoisted_11, [
          _createElementVNode("button", {
            class: "weft-button",
            type: "button",
            onClick: _cache[0] || (_cache[0] = ($event) => emit("first")),
            style: { flex: "1 1 0%", "min-width": "0" },
            "aria-label": props.firstLabel
          }, [
            _createElementVNode("span", _hoisted_13, _toDisplayString(props.firstLabel), 1)
          ], 8, _hoisted_12),
          !(props.secondLabel.length === 0) ? (_openBlock(), _createElementBlock("button", {
            key: 0,
            class: "weft-button",
            type: "button",
            onClick: _cache[1] || (_cache[1] = ($event) => emit("second")),
            style: { flex: "1 1 0%", "min-width": "0" },
            "aria-label": props.secondLabel
          }, [
            _createElementVNode("span", _hoisted_15, _toDisplayString(props.secondLabel), 1)
          ], 8, _hoisted_14)) : _createCommentVNode("v-if", true)
        ])
      ], 8, _hoisted_1);
    };
  }
});
