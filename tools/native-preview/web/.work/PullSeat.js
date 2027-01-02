import { defineComponent as _defineComponent } from "vue";
import { unref as _unref, createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
import { ref } from "vue";
import { useWeftLoop } from "./weft-width.ts";
export default _defineComponent({
  __name: "PullSeat",
  props: {
    tint: { type: null, required: true },
    after: { type: null, required: false, default: "var(--weft-duration-tint)" },
    share: { type: Number, required: false, default: 0 },
    running: { type: Boolean, required: false, default: false }
  },
  setup(__props) {
    const props = __props;
    const turn = useWeftLoop("var(--weft-duration-spring)", "over", props.after);
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-pull-seat weft-vstack",
        style: _normalizeStyle({
          width: "8px",
          height: "8px",
          background: props.tint,
          "border-radius": "var(--weft-radius-pill)",
          opacity: props.running ? _unref(turn) < 0.3 ? 0.55 + _unref(turn) * 1.5 : _unref(turn) < 0.6 ? 1 - (_unref(turn) - 0.3) * 1.5 : 0.55 : 0.2 + (props.share < 0 ? 0 : props.share > 1 ? 1 : props.share) * 0.8,
          transform: `translate(0px, ${props.running ? _unref(turn) < 0.3 ? _unref(turn) * -20 : _unref(turn) < 0.6 ? (_unref(turn) - 0.6) * 20 : 0 : 0}px) scale(${props.running ? 1 : 0.45 + (props.share < 0 ? 0 : props.share > 1 ? 1 : props.share) * 0.55})`,
          "justify-content": "center"
        })
      }, [..._cache[0] || (_cache[0] = [
        _createElementVNode("div", { class: "weft-spacer" }, null, -1)
      ])], 4);
    };
  }
});
