import { defineComponent as _defineComponent } from "vue";
import { renderList as _renderList, Fragment as _Fragment, openBlock as _openBlock, createElementBlock as _createElementBlock, createBlock as _createBlock } from "vue";
const _hoisted_1 = {
  class: "weft-story-progress-bars weft-hstack",
  style: { gap: "var(--weft-space-xxs)", width: "100%", "justify-content": "center" }
};
import ProgressBar from "./ProgressBar.js";
export default _defineComponent({
  __name: "StoryProgressBars",
  props: {
    count: { type: Number, required: true },
    index: { type: Number, required: true },
    progress: { type: Number, required: true },
    label: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(props.count, (_, segment) => {
          return _openBlock(), _createBlock(ProgressBar, {
            key: segment,
            share: segment < props.index ? 1 : segment === props.index ? Math.min(Math.max(props.progress, 0), 1) : 0,
            label: props.label,
            thickness: 3,
            overMedia: true,
            style: { flex: "1 1 0%", "min-width": "0" }
          }, null, 8, ["share", "label"]);
        }), 128))
      ]);
    };
  }
});
