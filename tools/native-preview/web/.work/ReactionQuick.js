import { defineComponent as _defineComponent } from "vue";
import { renderList as _renderList, Fragment as _Fragment, openBlock as _openBlock, createElementBlock as _createElementBlock, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, createVNode as _createVNode } from "vue";
const _hoisted_1 = {
  class: "weft-reaction-quick weft-hstack",
  style: {
    gap: "var(--weft-space-hair)",
    "padding-inline": "var(--weft-space-snug)",
    "padding-block": "var(--weft-space-fine5)"
  }
};
const _hoisted_2 = ["onClick", "aria-label"];
const _hoisted_3 = {
  class: "weft-text",
  style: { font: "var(--weft-type-title)" }
};
const _hoisted_4 = ["aria-label"];
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "ReactionQuick",
  props: {
    emojis: { type: Array, required: true },
    active: { type: Array, required: false, default: () => [] },
    expanded: { type: Boolean, required: false, default: false },
    expandLabel: { type: String, required: true }
  },
  emits: ["pick", "expand"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(props.emojis, (emoji) => {
          return _openBlock(), _createElementBlock("button", {
            key: emoji,
            class: "weft-button",
            type: "button",
            onClick: ($event) => emit("pick", emoji),
            style: _normalizeStyle({
              width: "38px",
              flex: "none",
              height: "38px",
              background: props.active.includes(emoji) ? "var(--weft-color-accentSubtle)" : "var(--weft-color-clear)",
              "border-radius": "var(--weft-radius-pill)",
              border: `${1.5}px solid ${props.active.includes(emoji) ? "var(--weft-color-accent)" : "var(--weft-color-clear)"}`
            }),
            "aria-label": emoji
          }, [
            _createElementVNode("span", _hoisted_3, _toDisplayString(emoji), 1)
          ], 12, _hoisted_2);
        }), 128)),
        _cache[1] || (_cache[1] = _createElementVNode("hr", {
          class: "weft-divider",
          style: {
            "border-top-color": "var(--weft-color-border)",
            width: "1px",
            flex: "none",
            height: "24px",
            "padding-inline": "var(--weft-space-hair)"
          }
        }, null, -1)),
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("expand")),
          style: { width: "38px", flex: "none", height: "38px" },
          "aria-label": props.expandLabel
        }, [
          _createVNode(Icon, {
            name: props.expanded ? "chevron-down" : "face",
            tint: "var(--weft-color-fgMuted)",
            size: 18
          }, null, 8, ["name"])
        ], 8, _hoisted_4)
      ]);
    };
  }
});
