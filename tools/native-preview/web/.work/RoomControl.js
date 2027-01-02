import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, createElementVNode as _createElementVNode, withCtx as _withCtx, toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-zstack",
  style: { "align-items": "flex-end", "justify-content": "flex-start" }
};
const _hoisted_3 = {
  class: "weft-hstack",
  style: { width: "42px", height: "42px", "justify-content": "center" }
};
const _hoisted_4 = {
  key: 0,
  class: "weft-text",
  style: {
    font: "var(--weft-type-micro)",
    "font-weight": 800,
    color: "var(--weft-color-onAccent)",
    "font-variant-numeric": "tabular-nums",
    "padding-inline": "var(--weft-space-xxs)",
    height: "18px",
    background: "var(--weft-color-accent)",
    "border-radius": "var(--weft-radius-pill)",
    border: `${1.5}px solid ${"var(--weft-color-onMedia)"}`,
    transform: "translate(3px, -3px)",
    "align-content": "center"
  }
};
const WeftGlassCapsule = { name: "WeftGlassCapsule", render: () => null };
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "RoomControl",
  props: {
    mark: { type: String, required: true },
    said: { type: String, required: true },
    on: { type: Boolean, required: false, default: false },
    waiting: { type: String, required: false, default: "" },
    plain: { type: Boolean, required: false, default: false },
    tint: { type: null, required: false, default: "var(--weft-color-onMedia)" }
  },
  emits: ["act"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-room-control weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("act")),
        "aria-label": props.said
      }, [
        _createElementVNode("div", _hoisted_2, [
          _createVNode(WeftGlassCapsule, {
            overMedia: !props.plain,
            lit: props.on ? "var(--weft-color-coral)" : "var(--weft-color-clear)"
          }, {
            default: _withCtx(() => [
              _createElementVNode("div", _hoisted_3, [
                _createVNode(Icon, {
                  name: props.mark,
                  tint: props.tint,
                  size: 17
                }, null, 8, ["name", "tint"])
              ])
            ]),
            _: 1
          }, 8, ["overMedia", "lit"]),
          !(props.waiting.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_4, _toDisplayString(props.waiting), 1)) : _createCommentVNode("v-if", true)
        ])
      ], 8, _hoisted_1);
    };
  }
});
