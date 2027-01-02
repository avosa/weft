import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    "font-weight": 600,
    color: "var(--weft-color-onMedia)",
    "--weft-line-limit": 1
  }
};
import CountMark from "./CountMark.js";
const WeftPersonFace = { name: "WeftPersonFace", render: () => null };
export default _defineComponent({
  __name: "SendOnTile",
  props: {
    name: { type: String, required: true },
    viewers: { type: String, required: true },
    label: { type: String, required: true },
    chosen: { type: Boolean, required: false, default: false }
  },
  emits: ["tap"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-send-on-tile weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("tap")),
        "aria-label": props.label
      }, [
        _createElementVNode("div", {
          class: "weft-vstack",
          style: _normalizeStyle({
            gap: "var(--weft-space-xxs)",
            width: "92px",
            "padding-block": "var(--weft-space-xs)",
            background: props.chosen ? "var(--weft-color-accent)" : "var(--weft-color-clear)",
            "border-radius": "var(--weft-radius-md)"
          })
        }, [
          _createVNode(WeftPersonFace, {
            name: props.name,
            size: 44
          }, null, 8, ["name"]),
          _createElementVNode("span", _hoisted_2, _toDisplayString(props.name), 1),
          _createVNode(CountMark, {
            mark: "eye",
            value: props.viewers,
            tint: "var(--weft-color-onMediaMuted)"
          }, null, 8, ["value"])
        ], 4)
      ], 8, _hoisted_1);
    };
  }
});
