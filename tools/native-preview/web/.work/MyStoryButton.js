import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["disabled", "aria-disabled"];
const _hoisted_2 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-xs)",
    "padding-inline-start": "var(--weft-space-xxs)",
    "padding-inline-end": "var(--weft-space-sm)",
    height: "48px",
    background: "var(--weft-color-surface)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const _hoisted_3 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 700,
    "--weft-line-limit": 1,
    color: "var(--weft-color-fg)"
  }
};
const WeftAvatar = { name: "WeftAvatar", render: () => null };
export default _defineComponent({
  __name: "MyStoryButton",
  props: {
    word: { type: String, required: true },
    photoUrl: { type: [String, null], required: false },
    name: { type: String, required: false, default: "" },
    busy: { type: Boolean, required: false, default: false }
  },
  emits: ["tap"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-my-story-button weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("tap")),
        disabled: props.busy,
        "aria-disabled": props.busy,
        style: _normalizeStyle({ "pointer-events": props.busy ? "none" : "auto", opacity: props.busy ? 0.6 : 1 })
      }, [
        _createElementVNode("div", _hoisted_2, [
          _createVNode(WeftAvatar, {
            url: props.photoUrl,
            name: props.name,
            size: 34
          }, null, 8, ["url", "name"]),
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.word), 1)
        ])
      ], 12, _hoisted_1);
    };
  }
});
