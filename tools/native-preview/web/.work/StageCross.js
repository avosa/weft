import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "StageCross",
  props: {
    accent: { type: null, required: true },
    label: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-stage-cross weft-zstack",
        style: _normalizeStyle({
          width: "22px",
          height: "22px",
          background: props.accent,
          "border-radius": "var(--weft-radius-pill)",
          border: "1px solid var(--weft-color-onMediaHairline)"
        }),
        "aria-label": props.label
      }, [
        _createVNode(Icon, {
          name: "info",
          tint: "var(--weft-color-onAccent)",
          size: 11
        })
      ], 12, _hoisted_1);
    };
  }
});
