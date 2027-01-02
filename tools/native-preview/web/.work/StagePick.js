import { defineComponent as _defineComponent } from "vue";
import { createElementVNode as _createElementVNode, toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = ["src"];
const _hoisted_3 = {
  class: "weft-vstack",
  style: {
    gap: "var(--weft-space-none)",
    width: "100%",
    "padding-top": "var(--weft-space-lg)",
    "padding-bottom": "var(--weft-space-fine7)",
    "padding-inline": "var(--weft-space-xxs)",
    background: "var(--weft-color-onMediaPane)"
  }
};
const _hoisted_4 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 700,
    color: "var(--weft-color-onMedia)",
    "--weft-line-limit": 1
  }
};
const _hoisted_5 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    color: "var(--weft-color-onMediaDim)",
    "--weft-line-limit": 1
  }
};
export default _defineComponent({
  __name: "StagePick",
  props: {
    faceUrl: { type: String, required: false, default: "" },
    name: { type: String, required: true },
    sub: { type: String, required: true },
    ring: { type: null, required: true },
    on: { type: Boolean, required: false, default: false }
  },
  emits: ["pick"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-stage-pick weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("pick")),
        style: { width: "100%" },
        "aria-label": props.name
      }, [
        _createElementVNode("div", {
          class: "weft-zstack",
          style: _normalizeStyle({
            "align-items": "flex-end",
            width: "100%",
            height: "112px",
            background: "var(--weft-color-inkBubble)",
            "border-radius": "var(--weft-radius-bubble)",
            border: `${3}px solid ${props.on ? props.ring : "var(--weft-color-clear)"}`
          })
        }, [
          _createElementVNode("img", {
            class: "weft-image",
            src: props.faceUrl,
            style: { "object-fit": "cover", width: "100%", height: "112px" },
            "aria-hidden": "true"
          }, null, 8, _hoisted_2),
          _createElementVNode("div", _hoisted_3, [
            _createElementVNode("span", _hoisted_4, _toDisplayString(props.name), 1),
            _createElementVNode("span", _hoisted_5, _toDisplayString(props.sub), 1)
          ])
        ], 4)
      ], 8, _hoisted_1);
    };
  }
});
