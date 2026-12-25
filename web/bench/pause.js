const lines = [['dom', 'Dom', 'Leave that. It\u2019s load-bearing.'], ['you', 'Sam', 'Of course.'], ['nell', 'Nell', 'Two sandwiches. One is yours.'], ['tam', 'Tam', 'did you SEE the clip, everybody has seen the clip, I\u2019ve seen it forty-one times'], ['bartleby', 'Bartleby', 'WOULD PREFER NOT TO']];
export default { skin: 'day', before: (app) => lines.forEach((l) => app.ui.talk.note(...l)) };
