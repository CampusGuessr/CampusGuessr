import { getMarkerLatLng } from './map/markers.js'

const guess = document.getElementById('guess');
export let roundOver = false;

guess.addEventListener('click' , () => {
    if (getMarkerLatLng() !== null) {
        roundOver = true;
    }
})

    



