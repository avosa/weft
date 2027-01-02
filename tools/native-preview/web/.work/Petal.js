import { defineComponent as _defineComponent } from "vue";
import { unref as _unref, createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
import { useWeftStillPreferred } from "./weft-width.ts";
export default _defineComponent({
  __name: "Petal",
  props: {
    across: { type: Number, required: true },
    open: { type: Number, required: true },
    turn: { type: Number, required: true }
  },
  setup(__props) {
    const props = __props;
    const weftStillPreferred = useWeftStillPreferred();
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-petal weft-vstack",
        style: _normalizeStyle({
          width: `${props.across * 0.085}px`,
          height: `${props.across * 0.23}px`,
          background: "var(--weft-color-accent)",
          "border-radius": "var(--weft-radius-pill)",
          opacity: _unref(weftStillPreferred) ? 0.42 : 0.42 - props.open * 0.28,
          transform: `translate(0px, ${_unref(weftStillPreferred) ? props.across * -0.46 : props.across * -(0.375 - props.open * 0.085)}px) rotate(${props.turn}deg)`,
          "justify-content": "center"
        }),
        "aria-hidden": "true"
      }, [..._cache[0] || (_cache[0] = [
        _createElementVNode("div", { class: "weft-spacer" }, null, -1)
      ])], 4);
    };
  }
});
