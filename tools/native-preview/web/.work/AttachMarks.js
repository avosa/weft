import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-attach-marks weft-hstack",
  style: { gap: "var(--weft-space-sm)" }
};
const _hoisted_2 = ["disabled", "aria-disabled", "aria-label"];
const _hoisted_3 = ["disabled", "aria-disabled", "aria-label"];
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "AttachMarks",
  props: {
    editing: { type: Boolean, required: false, default: false },
    libraryLabel: { type: String, required: true },
    cameraLabel: { type: String, required: true }
  },
  emits: ["library", "camera"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("library")),
          disabled: props.editing,
          "aria-disabled": props.editing,
          style: _normalizeStyle({ "pointer-events": props.editing ? "none" : "auto" }),
          "aria-label": props.libraryLabel
        }, [
          _createVNode(Icon, {
            name: "image",
            tint: props.editing ? "var(--weft-color-fgSubtle)" : "var(--weft-color-accent)",
            size: 22
          }, null, 8, ["tint"])
        ], 12, _hoisted_2),
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[1] || (_cache[1] = ($event) => emit("camera")),
          disabled: props.editing,
          "aria-disabled": props.editing,
          style: _normalizeStyle({ "pointer-events": props.editing ? "none" : "auto" }),
          "aria-label": props.cameraLabel
        }, [
          _createVNode(Icon, {
            name: "camera",
            tint: props.editing ? "var(--weft-color-fgSubtle)" : "var(--weft-color-accent)",
            size: 22
          }, null, 8, ["tint"])
        ], 12, _hoisted_3)
      ]);
    };
  }
});
