import { defineComponent as _defineComponent } from "vue";
import { renderList as _renderList, Fragment as _Fragment, openBlock as _openBlock, createElementBlock as _createElementBlock, createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle } from "vue";
const _hoisted_1 = ["aria-label"];
export default _defineComponent({
  __name: "PlacePips",
  props: {
    places: { type: Number, required: true },
    taken: { type: Number, required: true },
    label: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-place-pips weft-hstack",
        style: { gap: "var(--weft-space-xxs)", width: "100%", "justify-content": "center" },
        "aria-label": props.label,
        role: "group"
      }, [
        (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(props.places, (_, at) => {
          return _openBlock(), _createElementBlock("div", {
            key: at,
            class: "weft-zstack",
            style: _normalizeStyle({
              width: "28px",
              flex: "none",
              height: "5px",
              background: at < props.taken ? "var(--weft-color-accent)" : "var(--weft-color-surface2)",
              "border-radius": "var(--weft-radius-pill)"
            })
          }, [..._cache[0] || (_cache[0] = [
            _createElementVNode("div", { class: "weft-spacer" }, null, -1)
          ])], 4);
        }), 128))
      ], 8, _hoisted_1);
    };
  }
});
