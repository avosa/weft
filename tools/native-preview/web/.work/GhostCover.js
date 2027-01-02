import { defineComponent as _defineComponent } from "vue";
import { createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
export default _defineComponent({
  __name: "GhostCover",
  props: {
    turned: { type: Number, required: false, default: 0 },
    over: { type: Number, required: false, default: 0 },
    faded: { type: Number, required: false, default: 1 }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-ghost-cover weft-vstack",
        style: _normalizeStyle({
          width: "76px",
          height: "104px",
          background: "var(--weft-color-surface2)",
          "border-radius": "var(--weft-radius-lg)",
          transform: `translate(${props.over}px, 0px) rotate(${props.turned}deg)`,
          opacity: props.faded,
          "justify-content": "center"
        })
      }, [..._cache[0] || (_cache[0] = [
        _createElementVNode("div", { class: "weft-spacer" }, null, -1)
      ])], 4);
    };
  }
});
