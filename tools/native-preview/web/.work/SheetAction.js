import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, withCtx as _withCtx, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xs)", width: "100%", height: "50px", "justify-content": "center" }
};
const WeftGlassCapsule = { name: "WeftGlassCapsule", render: () => null };
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "SheetAction",
  props: {
    label: { type: String, required: true },
    mark: { type: String, required: true },
    tint: { type: null, required: false, default: "var(--weft-color-fg)" }
  },
  emits: ["tap"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-sheet-action weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("tap")),
        "aria-label": props.label
      }, [
        _createVNode(WeftGlassCapsule, null, {
          default: _withCtx(() => [
            _createElementVNode("div", _hoisted_2, [
              _createVNode(Icon, {
                name: props.mark,
                tint: props.tint,
                size: 13
              }, null, 8, ["name", "tint"]),
              _createElementVNode("span", {
                class: "weft-text",
                style: _normalizeStyle({
                  font: "var(--weft-type-callout)",
                  "font-weight": 600,
                  color: props.tint,
                  "--weft-line-limit": 1
                })
              }, _toDisplayString(props.label), 5)
            ])
          ]),
          _: 1
        })
      ], 8, _hoisted_1);
    };
  }
});
