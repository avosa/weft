import { defineComponent as _defineComponent } from "vue";
import { renderList as _renderList, Fragment as _Fragment, openBlock as _openBlock, createElementBlock as _createElementBlock, toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode } from "vue";
const _hoisted_1 = {
  class: "weft-reaction-grid weft-vstack",
  style: { gap: "var(--weft-space-xs)", width: "292px" }
};
const _hoisted_2 = { class: "weft-scroll weft-scroll-across" };
const _hoisted_3 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xs)", "padding-inline": "var(--weft-space-sm)" }
};
const _hoisted_4 = ["onClick"];
const _hoisted_5 = {
  class: "weft-scroll",
  style: { height: "214px", flex: "none" }
};
const _hoisted_6 = {
  class: "weft-grid",
  style: { "--weft-columns": 7, gap: "var(--weft-space-xxs)", padding: "var(--weft-space-xs)" }
};
const _hoisted_7 = ["onClick", "aria-label"];
const _hoisted_8 = {
  class: "weft-text",
  style: { font: "var(--weft-type-title)" }
};
export default _defineComponent({
  __name: "ReactionGrid",
  props: {
    titles: { type: Array, required: true },
    chosen: { type: Number, required: false, default: 0 },
    emojis: { type: Array, required: true },
    active: { type: Array, required: false, default: () => [] }
  },
  emits: ["family", "pick"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("div", _hoisted_3, [
            (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(props.titles.length, (_, index) => {
              return _openBlock(), _createElementBlock("button", {
                key: props.titles[index],
                class: "weft-button",
                type: "button",
                onClick: ($event) => emit("family", index),
                style: _normalizeStyle({
                  "padding-inline": "var(--weft-space-fine10)",
                  "padding-block": "var(--weft-space-xxs)",
                  background: index === props.chosen ? "var(--weft-color-elevated)" : "var(--weft-color-clear)",
                  "border-radius": "var(--weft-radius-pill)"
                })
              }, [
                _createElementVNode("span", {
                  class: "weft-text",
                  style: _normalizeStyle({
                    font: "var(--weft-type-caption)",
                    color: index === props.chosen ? "var(--weft-color-fg)" : "var(--weft-color-fgMuted)"
                  })
                }, _toDisplayString(props.titles[index]), 5)
              ], 12, _hoisted_4);
            }), 128))
          ])
        ]),
        _createElementVNode("div", _hoisted_5, [
          _createElementVNode("div", _hoisted_6, [
            (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(props.emojis, (emoji) => {
              return _openBlock(), _createElementBlock("button", {
                key: emoji,
                class: "weft-button",
                type: "button",
                onClick: ($event) => emit("pick", emoji),
                style: _normalizeStyle({
                  width: "36px",
                  height: "36px",
                  background: props.active.includes(emoji) ? "var(--weft-color-accentSubtle)" : "var(--weft-color-clear)",
                  "border-radius": "var(--weft-radius-sm)"
                }),
                "aria-label": emoji
              }, [
                _createElementVNode("span", _hoisted_8, _toDisplayString(emoji), 1)
              ], 12, _hoisted_7);
            }), 128))
          ])
        ])
      ]);
    };
  }
});
