import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-match-controls weft-hstack",
  style: { gap: "var(--weft-space-xs)", width: "100%", "justify-content": "center" }
};
const _hoisted_2 = ["aria-label"];
const _hoisted_3 = ["aria-label"];
const _hoisted_4 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-xxs)",
    "padding-inline": "var(--weft-space-sm)",
    height: "36px",
    width: "100%",
    background: "var(--weft-color-onMediaPane)",
    "border-radius": "var(--weft-radius-pill)",
    "justify-content": "center"
  }
};
const _hoisted_5 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", "font-weight": 700, color: "var(--weft-color-onMedia)" }
};
const _hoisted_6 = ["aria-label"];
const _hoisted_7 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-xxs)",
    "padding-inline": "var(--weft-space-sm)",
    height: "36px",
    width: "100%",
    background: "var(--weft-color-coralSoft)",
    "border-radius": "var(--weft-radius-pill)",
    "justify-content": "center"
  }
};
const _hoisted_8 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", "font-weight": 700, color: "var(--weft-color-coralDeep)" }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "MatchControls",
  props: {
    surgeLabel: { type: String, required: true },
    extendLabel: { type: String, required: true },
    endLabel: { type: String, required: true },
    surging: { type: Boolean, required: false, default: false },
    surgeLeft: { type: String, required: false, default: "" }
  },
  emits: ["surge", "extend", "end"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("surge")),
          style: { flex: "1 1 0%", "min-width": "0" },
          "aria-label": props.surgeLabel
        }, [
          _createElementVNode("div", {
            class: "weft-hstack",
            style: _normalizeStyle({
              gap: "var(--weft-space-xxs)",
              "padding-inline": "var(--weft-space-sm)",
              height: "36px",
              width: "100%",
              background: props.surging ? "var(--weft-color-accent)" : "var(--weft-color-onMediaPane)",
              "border-radius": "var(--weft-radius-pill)",
              "justify-content": "center"
            })
          }, [
            _createVNode(Icon, {
              name: "bolt",
              tint: props.surging ? "var(--weft-color-onAccent)" : "var(--weft-color-onMedia)",
              size: 14
            }, null, 8, ["tint"]),
            _createElementVNode("span", {
              class: "weft-text",
              style: _normalizeStyle({
                font: "var(--weft-type-caption)",
                "font-weight": 700,
                color: props.surging ? "var(--weft-color-onAccent)" : "var(--weft-color-onMedia)"
              })
            }, _toDisplayString(props.surging ? props.surgeLeft : props.surgeLabel), 5)
          ], 4)
        ], 8, _hoisted_2),
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[1] || (_cache[1] = ($event) => emit("extend")),
          style: { flex: "1 1 0%", "min-width": "0" },
          "aria-label": props.extendLabel
        }, [
          _createElementVNode("div", _hoisted_4, [
            _createVNode(Icon, {
              name: "plus",
              tint: "var(--weft-color-onMedia)",
              size: 14
            }),
            _createElementVNode("span", _hoisted_5, _toDisplayString(props.extendLabel), 1)
          ])
        ], 8, _hoisted_3),
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[2] || (_cache[2] = ($event) => emit("end")),
          style: { flex: "1 1 0%", "min-width": "0" },
          "aria-label": props.endLabel
        }, [
          _createElementVNode("div", _hoisted_7, [
            _createVNode(Icon, {
              name: "flag",
              tint: "var(--weft-color-coralDeep)",
              size: 14
            }),
            _createElementVNode("span", _hoisted_8, _toDisplayString(props.endLabel), 1)
          ])
        ], 8, _hoisted_6)
      ]);
    };
  }
});
