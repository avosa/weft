import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, createElementVNode as _createElementVNode, toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-zstack",
  style: { width: "28px", flex: "none" }
};
const _hoisted_3 = {
  key: 0,
  class: "weft-vstack",
  style: {
    width: "8px",
    flex: "none",
    height: "8px",
    background: "var(--weft-color-coral)",
    "border-radius": "var(--weft-radius-pill)",
    "justify-content": "center"
  }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "MenuRow",
  props: {
    title: { type: String, required: true },
    mark: { type: String, required: true },
    tint: { type: null, required: false, default: "var(--weft-color-fg)" },
    here: { type: Boolean, required: false, default: false },
    waiting: { type: Boolean, required: false, default: false },
    tight: { type: Boolean, required: false, default: false }
  },
  emits: ["tap"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-menu-row weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("tap")),
        style: { width: "100%" },
        "aria-label": props.title
      }, [
        _createElementVNode("div", {
          class: "weft-hstack",
          style: _normalizeStyle({
            gap: "var(--weft-space-md)",
            "padding-inline": "var(--weft-space-md)",
            "padding-block": props.tight ? "var(--weft-space-sm)" : "var(--weft-space-none)",
            height: `${props.tight ? 44 : 60}px`,
            background: props.here ? "var(--weft-color-irisSoft)" : "var(--weft-color-clear)",
            "border-radius": "var(--weft-radius-pill)",
            width: "100%",
            "justify-content": "center"
          })
        }, [
          _createElementVNode("div", _hoisted_2, [
            _createVNode(Icon, {
              name: props.mark,
              tint: props.here ? "var(--weft-color-irisDeep)" : props.tint,
              size: 13
            }, null, 8, ["name", "tint"])
          ]),
          _createElementVNode("span", {
            class: "weft-text",
            style: _normalizeStyle({
              font: "var(--weft-type-callout)",
              "font-weight": props.here ? 600 : 500,
              color: props.here ? "var(--weft-color-irisDeep)" : props.tint
            })
          }, _toDisplayString(props.title), 5),
          _cache[2] || (_cache[2] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
          props.waiting ? (_openBlock(), _createElementBlock("div", _hoisted_3, [..._cache[1] || (_cache[1] = [
            _createElementVNode("div", { class: "weft-spacer" }, null, -1)
          ])])) : _createCommentVNode("v-if", true)
        ], 4)
      ], 8, _hoisted_1);
    };
  }
});
