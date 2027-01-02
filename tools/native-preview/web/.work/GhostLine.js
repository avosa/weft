import { defineComponent as _defineComponent } from "vue";
import { createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
export default _defineComponent({
  __name: "GhostLine",
  props: {
    share: { type: Number, required: false, default: 1 }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-ghost-line weft-vstack",
        style: _normalizeStyle({
          width: `${props.share * 100}%`,
          height: "10px",
          background: "var(--weft-color-surface2)",
          "border-radius": "var(--weft-radius-pill)",
          "justify-content": "center"
        })
      }, [..._cache[0] || (_cache[0] = [
        _createElementVNode("div", { class: "weft-spacer" }, null, -1)
      ])], 4);
    };
  }
});
