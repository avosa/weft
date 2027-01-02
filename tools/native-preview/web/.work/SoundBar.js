import { defineComponent as _defineComponent } from "vue";
import { createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
export default _defineComponent({
  __name: "SoundBar",
  props: {
    tint: { type: null, required: false, default: "var(--weft-color-accent)" },
    through: { type: Number, required: false, default: 0 }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-sound-bar weft-vstack",
        style: _normalizeStyle({
          width: "3px",
          height: `${5 + props.through * 13}px`,
          background: props.tint,
          "border-radius": "var(--weft-radius-pill)",
          "justify-content": "center"
        })
      }, [..._cache[0] || (_cache[0] = [
        _createElementVNode("div", { class: "weft-spacer" }, null, -1)
      ])], 4);
    };
  }
});
