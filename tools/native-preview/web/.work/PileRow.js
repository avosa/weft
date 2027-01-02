import { defineComponent as _defineComponent } from "vue";
import { renderList as _renderList, Fragment as _Fragment, openBlock as _openBlock, createElementBlock as _createElementBlock, normalizeStyle as _normalizeStyle, createBlock as _createBlock, toDisplayString as _toDisplayString, createCommentVNode as _createCommentVNode, createElementVNode as _createElementVNode, createVNode as _createVNode } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xs)", width: "100%", "justify-content": "center" }
};
const _hoisted_3 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-none)" }
};
const _hoisted_4 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", "font-weight": 600, color: "var(--weft-color-fgMuted)" }
};
const WeftAvatar = { name: "WeftAvatar", render: () => null };
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "PileRow",
  props: {
    faces: { type: Array, required: true },
    shown: { type: Number, required: false, default: 4 },
    more: { type: String, required: false, default: "" },
    count: { type: String, required: true },
    label: { type: String, required: true }
  },
  emits: ["tap"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-pile-row weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("tap")),
        style: { width: "100%" },
        "aria-label": props.label
      }, [
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("div", _hoisted_3, [
            (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(props.shown, (_, at) => {
              return _openBlock(), _createBlock(WeftAvatar, {
                key: at,
                url: props.faces[at],
                name: "",
                size: 24,
                style: _normalizeStyle({ transform: `translate(${-(8 * at)}px, 0px)` })
              }, null, 8, ["url", "style"]);
            }), 128)),
            !(props.more.length === 0) ? (_openBlock(), _createElementBlock("span", {
              key: 0,
              class: "weft-text",
              style: _normalizeStyle({
                font: "var(--weft-type-caption)",
                "font-weight": 700,
                color: "var(--weft-color-fgMuted)",
                width: "24px",
                flex: "none",
                height: "24px",
                background: "var(--weft-color-surface2)",
                "border-radius": "var(--weft-radius-pill)",
                transform: `translate(${-(8 * props.shown)}px, 0px)`,
                "text-align": "center",
                "align-content": "center"
              })
            }, _toDisplayString(props.more), 5)) : _createCommentVNode("v-if", true)
          ]),
          _createElementVNode("span", _hoisted_4, _toDisplayString(props.count), 1),
          _cache[1] || (_cache[1] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
          _createVNode(Icon, {
            name: "chevron-right",
            tint: "var(--weft-color-fgSubtle)",
            size: 13
          })
        ])
      ], 8, _hoisted_1);
    };
  }
});
