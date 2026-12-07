import { initMap, resetMap} from './map/map.js'
import { initMarker, resetMarker } from './map/markers.js'
import {  getCurrentRoundImaged } from "./api.js"

export const myMap = initMap();
export const map = document.getElementById('map');
const photo = document.getElementById('photo');

getCurrentRoundImaged();
initMarker(myMap);

export function swapPanels(){
    map.classList.toggle('big');
    map.classList.toggle('small')

    photo.classList.toggle('big');
    photo.classList.toggle('small')
}

map.addEventListener('click', () => {
    if(map.classList.contains('small')){ 
        swapPanels();
        myMap.invalidateSize();
    }
})

photo.addEventListener('click' , () => {
    if(photo.classList.contains('small')){
        swapPanels();
        myMap.invalidateSize();
    }
})

export function reset( myMap ){
    if(map.classList.contains('small')){
        swapPanels();
    }

    resetMarker();
    resetMap();

}